use samagon_aseprite::ASEPRITE_COLOR_PROFILE_FLAG_SPECIAL_FIXED_GAMMA;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_BACKGROUND;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_EDITABLE;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_LAYER_GROUP_DISPLAY_COLLAPSED;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_LOCK_MOVEMENT;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_PREFER_LINKED_CELS;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_REFERENCE_LAYER;
use samagon_aseprite::ASEPRITE_LAYER_FLAG_VISIBLE;
use samagon_aseprite::ASEPRITE_PALETTE_ENTRY_FLAG_HAS_NAME;
use samagon_aseprite::AsepriteCelData;
use samagon_aseprite::AsepriteFrameChunkData;
use samagon_aseprite::utils::get_blend_mode_name;
use samagon_aseprite::utils::get_cel_type_name;
use samagon_aseprite::utils::get_chunk_name;
use samagon_aseprite::utils::get_color_depth_name;
use samagon_aseprite::utils::get_color_profile_name;
use samagon_aseprite::utils::get_layer_type_name;

use crate::cli::AsepriteCommonArgs;

pub(super) fn main(args: &AsepriteCommonArgs) -> anyhow::Result<()> {
    let file = super::load_file(args)?;

    println!("File: {}", args.path.display());

    println!("Frames: {}", file.header.frame_count);
    println!("Width: {}", file.header.width);
    println!("Height: {}", file.header.height);

    let color_depth_name = get_color_depth_name(file.header.color_depth);

    println!(
        "Color depth: {color_depth_name} ({})",
        file.header.color_depth
    );

    println!("Frames:");

    for (frame_idx, frame) in file.frames.iter().enumerate() {
        println!("  Frame #{frame_idx}");

        println!("  Duration: {}", frame.header.duration_milliseconds);
        println!("  Chunks: {}", frame.actual_chunk_count);

        for (chunk_idx, chunk) in frame.chunks.iter().enumerate() {
            println!("    Chunk #{chunk_idx}");

            let chunk_name = get_chunk_name(chunk.header.chunk_type);

            println!(
                "      Type: {chunk_name} ({:#06x})",
                chunk.header.chunk_type
            );

            match chunk.data {
                AsepriteFrameChunkData::Palette {
                    palette_size_total,
                    color_index_first,
                    color_index_last,
                    actual_entry_count,
                    ref entries,
                    ..
                } => {
                    println!("      Palette size total: {palette_size_total}");
                    println!("      First color index to change: {color_index_first}");
                    println!("      Last color index to change: {color_index_last}");
                    println!("      Actual entry count: {actual_entry_count}");

                    for (entry_idx, entry) in entries.iter().enumerate() {
                        println!("        Entry #{entry_idx}");
                        println!("        Flags:");
                        println!(
                            "          Has name: {}",
                            entry.flags.contains(ASEPRITE_PALETTE_ENTRY_FLAG_HAS_NAME)
                        );
                        println!(
                            "        Color (RGBA): {} {} {} {}",
                            entry.red, entry.green, entry.blue, entry.alpha
                        );
                        if let Some(ref color_name) = entry.color_name {
                            println!("        Color name: {}", color_name.actual_string);
                        } else {
                            println!("        Color name: None");
                        }
                    }
                }
                AsepriteFrameChunkData::OldPalette {
                    ref packet_count,
                    ref packets,
                } => {
                    println!("      Packet count: {packet_count}");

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

                    println!("      Profile type: {profile_type_name} ({profile_type})");
                    println!("      Gamma: {}.{}", gamma.integer, gamma.fractional);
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

                    println!("      Layer type: {layer_type_name} ({layer_type})");
                    println!("      Layer child level: {child_level}");
                    println!("      Blend mode: {blend_mode_name} ({blend_mode})");
                    println!("      Opacity: {opacity}");
                    println!("      Name: {}", name.actual_string);
                    if let Some(tileset_index) = tileset_index {
                        println!("      Tileset index: {tileset_index}");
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

                    println!("      Layer index: {layer_index}");
                    println!("      X position: {x}");
                    println!("      Y position: {y}");
                    println!("      Opacity level: {opacity_level}");
                    println!("      Cel type: {cel_type_name} ({cel_type})");
                    println!("      Z-Index: {z_index}");

                    match data {
                        AsepriteCelData::Raw { width, height, .. } => {
                            println!("      Width: {width}");
                            println!("      Height: {height}");
                        }
                        AsepriteCelData::LinkedCel { frame_position } => {
                            println!("      Frame position to link with: {frame_position}");
                        }
                        AsepriteCelData::CompressedImage { width, height, .. } => {
                            println!("      Width: {width}");
                            println!("      Height: {height}");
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
                            println!("      Width: {width}");
                            println!("      Height: {height}");
                            println!("      Bits per tile: {bits_per_tile}");
                            println!("      Bitmask for tile ID: {tile_id_bitmask}");
                            println!("      Bitmask for X flip: {x_flip_bitmask}");
                            println!("      Bitmask for Y flip: {y_flip_bitmask}");
                            println!(
                                "      Bitmask for diagonal flip (swap X/Y): {diagonal_flip_bitmask}"
                            );
                        }
                    }
                }
            }
        }
    }

    Ok(())
}
