use std::env;
use std::ffi::OsStr;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use anyhow::Context;

fn read_env<K: AsRef<OsStr>>(key: K) -> anyhow::Result<String> {
    env::var(&key).with_context(|| format!("failed to read {:?} env var", key.as_ref()))
}

fn build_meson_targets<P: AsRef<Path>>(out_dir: P) -> anyhow::Result<()> {
    println!();
    println!("*** Building meson targets ***");
    println!();

    let debug = read_env("DEBUG")?;

    let buildtype = match debug.as_str() {
        "true" => "debug",
        "false" => "release",
        other => anyhow::bail!("environment boolean variable DEBUG contains {other:?}"),
    };

    let meson_build_dir = out_dir.as_ref().join("meson-build");

    let setup_status = Command::new("meson")
        .arg("setup")
        .arg("--reconfigure")
        .arg(meson_build_dir.as_os_str())
        .arg("--buildtype")
        .arg(buildtype)
        .status()
        .context("failed to setup meson build directory")?;

    anyhow::ensure!(setup_status.success(), "meson setup failed");

    let compile_status = Command::new("ninja")
        .arg("-C")
        .arg(meson_build_dir.as_os_str())
        .status()
        .context("failed to compile meson build directory")?;

    anyhow::ensure!(compile_status.success(), "ninja compilation failed");

    // Add meson output dir to rustc's library search path
    println!("cargo::rustc-link-search={}", meson_build_dir.display());

    // Ask rustc to link rust binary to library produced by meson
    println!("cargo::rustc-link-lib=samagon");

    // Rerun this build script if meson build definition changes
    println!("cargo::rerun-if-changed=meson.build");

    // Rerun this build script if C sources change
    println!("cargo::rerun-if-changed=src/engine/sdl3.c");
    println!("cargo::rerun-if-changed=src/engine/sdl3.h");
    println!("cargo::rerun-if-changed=src/engine/sdl3_events.c");
    println!("cargo::rerun-if-changed=src/engine/sdl3_events.h");
    println!("cargo::rerun-if-changed=src/engine/sdl3_image.c");
    println!("cargo::rerun-if-changed=src/engine/sdl3_image.h");
    println!("cargo::rerun-if-changed=src/engine/sdl3_rendering.c");
    println!("cargo::rerun-if-changed=src/engine/sdl3_rendering.h");
    println!("cargo::rerun-if-changed=src/engine/sdl3_surface.c");
    println!("cargo::rerun-if-changed=src/engine/sdl3_surface.h");
    println!("cargo::rerun-if-changed=src/engine/sdl3_windowing.c");
    println!("cargo::rerun-if-changed=src/engine/sdl3_windowing.h");
    println!("cargo::rerun-if-changed=src/smgn_utils.h");

    println!();
    println!(
        "Meson targets have been built into: {}",
        meson_build_dir.display()
    );
    println!();

    Ok(())
}

fn generate_bindings<P: AsRef<Path>>(out_dir: P) -> anyhow::Result<()> {
    println!();
    println!("*** Generating bindings ***");
    println!();

    let bindings_path = out_dir.as_ref().join("bindings.rs");

    bindgen::builder()
        .header("src/lib.h")
        .clang_arg("-std=c23")
        .allowlist_item("smgn_.*")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .default_enum_style(bindgen::EnumVariation::ModuleConsts)
        .generate()
        .context("failed to generate bindings")?
        .write_to_file(&bindings_path)
        .context("failed to write bindings to file")?;

    println!();
    println!(
        "Bindings have been generated into: {}",
        bindings_path.display()
    );
    println!();

    Ok(())
}

fn main() -> anyhow::Result<()> {
    let out_dir = read_env("OUT_DIR").context("failed to get output directory")?;
    let out_dir = PathBuf::from(out_dir);

    build_meson_targets(&out_dir).context("failed to setup FFI linking")?;

    generate_bindings(&out_dir).context("failed to generate C bindings with bindgen")?;

    Ok(())
}
