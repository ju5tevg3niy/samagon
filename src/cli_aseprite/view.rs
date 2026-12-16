use std::time::Instant;

use anyhow::Context;

use crate::cli::AsepriteCommonArgs;
use crate::engine::core::SmgnEvent;
use crate::engine::core::SmgnEventProvider;
use crate::engine::sdl3::SDL3VSyncType;
use crate::engine::sdl3::SDL3Wrapper;

pub(super) fn main(args: &AsepriteCommonArgs) -> anyhow::Result<()> {
    let _file = super::load_file(args)?;

    println!("File: {}", args.path.display());

    let sdl3 = SDL3Wrapper::init().context("failed to init SDL3Wrapper")?;

    let window = sdl3.create_window().context("failed to create window")?;

    log::debug!("The window is: {window:#?}");

    let mut renderer = window
        .create_renderer()
        .context("failed to create renderer")?;

    renderer
        .set_vsync(SDL3VSyncType::EveryRefresh)
        .context("failed to enable VSync for renderer")?;

    log::debug!("The renderer is: {renderer:#?}");

    let mut events = sdl3.get_event_provider();

    log::debug!("The event provider is: {events:#?}");

    let image_surface = sdl3
        .create_surface(100, 100)
        .context("failed to create surface")?;

    log::debug!("The surface is: {image_surface:#?}");

    let mut run_loop = true;
    let mut fps = 0;

    let _start_time = Instant::now();

    let mut prev = Instant::now();

    log::info!("Starting loop");

    while run_loop {
        while let Some(event) = events.get_event() {
            match event {
                SmgnEvent::Quit => run_loop = false,
            }
        }

        renderer
            .render_start(80, 80, 80)
            .context("failed to start rendering")?;

        renderer
            .render_finish()
            .context("failed to finish rendering")?;

        fps += 1;

        let now = Instant::now();

        if (now - prev).as_secs() >= 1 {
            window
                .set_title(&format!("FPS: {fps}"))
                .context("failed to set window title")?;

            prev = now;
            fps = 0;
        }
    }

    log::info!("Finishing...");

    Ok(())
}
