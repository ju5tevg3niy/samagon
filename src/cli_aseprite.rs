use std::time::Instant;

use anyhow::Context;

use samagon_aseprite::ASEPRITE_COLOR_PROFILE_FLAG_SPECIAL_FIXED_GAMMA;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_BACKGROUND;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_EDITABLE;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_LAYER_GROUP_DISPLAY_COLLAPSED;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_LOCK_MOVEMENT;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_PREFER_LINKED_CELS;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_REFERENCE_LAYER;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_VISIBLE;
use samagon_aseprite::AsepriteCelData;
use samagon_aseprite::AsepriteFile;
use samagon_aseprite::AsepriteFrameChunkData;
use samagon_aseprite::utils::get_blend_mode_name;
use samagon_aseprite::utils::get_cel_type_name;
use samagon_aseprite::utils::get_chunk_name;
use samagon_aseprite::utils::get_color_depth_name;
use samagon_aseprite::utils::get_color_profile_name;
use samagon_aseprite::utils::get_layer_type_name;

use crate::cli::AsepriteArgs;
use crate::cli::AsepriteCommand;
use crate::cli::AsepriteCommonArgs;
use crate::engine::core::SmgnEvent;
use crate::engine::core::SmgnEventProvider;
use crate::engine::sdl3::SDL3VSyncType;
use crate::engine::sdl3::SDL3Wrapper;

pub fn main(args: AsepriteArgs) -> anyhow::Result<()> {
    match args.command {
        AsepriteCommand::Info(aseprite_common_args) => {
            print_info(&aseprite_common_args).context("failed to execute Info command")?;
        }
        AsepriteCommand::View(aseprite_common_args) => {
            view_file(&aseprite_common_args).context("failed to execute View command")?;
        }
    }

    Ok(())
}

fn print_info(args: &AsepriteCommonArgs) -> anyhow::Result<()> {
    let file = load_file(args)?;

    println!("File: {}", args.path.display());

    println!("Frames: {}", file.header.frame_count.0);
    println!("Width: {}", file.header.width.0);
    println!("Height: {}", file.header.height.0);

    let color_depth_name = get_color_depth_name(file.header.color_depth);

    println!(
        "Color depth: {color_depth_name} ({})",
        file.header.color_depth.0
    );

    println!("Frames:");

    for (frame_idx, frame) in file.frames.iter().enumerate() {
        println!("  Frame #{frame_idx}");

        println!("  Duration: {}", frame.header.duration_milliseconds.0);
        println!("  Chunks: {}", frame.actual_chunk_count);

        for (chunk_idx, chunk) in frame.chunks.iter().enumerate() {
            println!("    Chunk #{chunk_idx}");

            let chunk_name = get_chunk_name(chunk.header.chunk_type);

            println!(
                "      Type: {chunk_name} ({:#06x})",
                chunk.header.chunk_type.0
            );

            match chunk.data {
                AsepriteFrameChunkData::OldPalette {
                    ref packet_count,
                    ref packets,
                } => {
                    println!("      Packet count: {}", packet_count.0);

                    for (packet_idx, packet) in packets.iter().enumerate() {
                        println!("        Packet #{packet_idx}");
                        println!("        Color count: {}", packet.actual_color_count);
                    }
                }
                AsepriteFrameChunkData::ColorProfile {
                    profile_type,
                    flags,
                    gamma,
                    ..
                } => {
                    let profile_type_name = get_color_profile_name(profile_type);

                    println!(
                        "      Profile type: {profile_type_name} ({})",
                        profile_type.0
                    );
                    println!("      Gamma: {}.{}", gamma.integer.0, gamma.fractional.0);
                    println!("      Flags:");
                    println!(
                        "        Special fixed gamma: {}",
                        flags.contains(ASEPRITE_COLOR_PROFILE_FLAG_SPECIAL_FIXED_GAMMA)
                    );
                }
                AsepriteFrameChunkData::Layer {
                    flags,
                    layer_type,
                    child_level,
                    blend_mode,
                    opacity,
                    ref name,
                    tileset_index,
                    uuid,
                    ..
                } => {
                    let layer_type_name = get_layer_type_name(layer_type);
                    let blend_mode_name = get_blend_mode_name(blend_mode);

                    println!("      Layer type: {layer_type_name} ({})", layer_type.0);
                    println!("      Layer child level: {}", child_level.0);
                    println!("      Blend mode: {blend_mode_name} ({})", blend_mode.0);
                    println!("      Opacity: {}", opacity.0);
                    println!("      Name: {}", name.actual_string);
                    if let Some(tileset_index) = tileset_index {
                        println!("      Tileset index: {}", tileset_index.0);
                    } else {
                        println!("      Tileset index: None");
                    }
                    if let Some(uuid) = uuid {
                        println!("      UUID: {uuid:02x?}");
                    } else {
                        println!("      UUID: None");
                    }
                    println!("      Flags:");
                    println!(
                        "        Visible: {}",
                        flags.contains(ASEPRITE_LAYER_FLAG_VISIBLE)
                    );
                    println!(
                        "        Editable: {}",
                        flags.contains(ASEPRITE_LAYER_FLAG_EDITABLE)
                    );
                    println!(
                        "        Lock movement: {}",
                        flags.contains(ASEPRITE_LAYER_FLAG_LOCK_MOVEMENT)
                    );
                    println!(
                        "        Background: {}",
                        flags.contains(ASEPRITE_LAYER_FLAG_BACKGROUND)
                    );
                    println!(
                        "        Prefer linked cels: {}",
                        flags.contains(ASEPRITE_LAYER_FLAG_PREFER_LINKED_CELS)
                    );
                    println!(
                        "        Layer group display collapsed: {}",
                        flags.contains(ASEPRITE_LAYER_FLAG_LAYER_GROUP_DISPLAY_COLLAPSED)
                    );
                    println!(
                        "        Reference layer: {}",
                        flags.contains(ASEPRITE_LAYER_FLAG_REFERENCE_LAYER)
                    );
                }
                AsepriteFrameChunkData::Cel {
                    layer_index,
                    x,
                    y,
                    opacity_level,
                    cel_type,
                    z_index,
                    ref data,
                    ..
                } => {
                    let cel_type_name = get_cel_type_name(cel_type);

                    println!("      Layer index: {}", layer_index.0);
                    println!("      X position: {}", x.0);
                    println!("      Y position: {}", y.0);
                    println!("      Opacity level: {}", opacity_level.0);
                    println!("      Cel type: {cel_type_name} ({})", cel_type.0);
                    println!("      Z-Index: {}", z_index.0);

                    match data {
                        AsepriteCelData::Raw { width, height, .. } => {
                            println!("      Width: {}", width.0);
                            println!("      Height: {}", height.0);
                        }
                        AsepriteCelData::LinkedCel { frame_position } => {
                            println!("      Frame position to link with: {}", frame_position.0);
                        }
                        AsepriteCelData::CompressedImage { width, height, .. } => {
                            println!("      Width: {}", width.0);
                            println!("      Height: {}", height.0);
                        }
                        AsepriteCelData::CompressedTilemap {
                            width,
                            height,
                            bits_per_tile,
                            tile_id_bitmask,
                            x_flip_bitmask,
                            y_flip_bitmask,
                            diagonal_flip_bitmask,
                            ..
                        } => {
                            println!("      Width: {}", width.0);
                            println!("      Height: {}", height.0);
                            println!("      Bits per tile: {}", bits_per_tile.0);
                            println!("      Bitmask for tile ID: {}", tile_id_bitmask.0);
                            println!("      Bitmask for X flip: {}", x_flip_bitmask.0);
                            println!("      Bitmask for Y flip: {}", y_flip_bitmask.0);
                            println!(
                                "      Bitmask for diagonal flip (swap X/Y): {}",
                                diagonal_flip_bitmask.0
                            );
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

fn view_file(args: &AsepriteCommonArgs) -> anyhow::Result<()> {
    let _file = load_file(args)?;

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

fn load_file(aseprite_common_args: &AsepriteCommonArgs) -> anyhow::Result<AsepriteFile> {
    samagon_aseprite::read_file(&aseprite_common_args.path).context("failed to load Aseprite file")
}
