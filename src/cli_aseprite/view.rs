use std::io::Read;

use anyhow::Context;
use flate2::read::ZlibDecoder;

use samagon_aseprite::AsepriteCelData;
use samagon_aseprite::AsepriteFrameChunkData;

use crate::cli::AsepriteCommonArgs;
use crate::engine::events::SmgnEvent;
use crate::engine::events::SmgnEventProvider;
use crate::engine::sdl3::Renderer;
use crate::engine::sdl3::SDL3EventProvider;
use crate::engine::sdl3::SDL3PixelFormat;
use crate::engine::sdl3::SDL3VSyncType;
use crate::engine::sdl3::SDL3Wrapper;
use crate::engine::sdl3::Texture;
use crate::main_loop;
use crate::main_loop::LoopState;
use crate::main_loop::MainLoopCallbacks;
use crate::main_loop::MainLoopConfig;

#[derive(Default)]
struct Debug {
    strings: Vec<(f32, f32, String)>,
    strs: Vec<(f32, f32, &'static str)>,
    next_info_pos: u16,
}

impl Debug {
    fn add_string(&mut self, x: f32, y: f32, text: String) {
        self.strings.push((x, y, text));
    }

    fn add_str(&mut self, x: f32, y: f32, text: &'static str) {
        self.strs.push((x, y, text));
    }

    fn clear(&mut self) {
        self.strings.clear();
        self.strs.clear();
        self.next_info_pos = 0;
    }

    fn render_internal(renderer: &Renderer, x: f32, y: f32, text: &str) -> anyhow::Result<()> {
        renderer
            .render_debug_text(x, y, text)
            .context("failed to render debug text")?;

        Ok(())
    }

    fn render(&self, renderer: &Renderer) -> anyhow::Result<()> {
        log::trace!(
            "Rendering debug strings: {} strings, {} strs",
            self.strings.len(),
            self.strs.len()
        );

        for text in &self.strings {
            Self::render_internal(renderer, text.0, text.1, &text.2)?;
        }

        for text in &self.strs {
            Self::render_internal(renderer, text.0, text.1, text.2)?;
        }

        Ok(())
    }

    fn add_info_string(&mut self, text: String) {
        self.add_string(0.0, self.next_info_pos as f32, text);
        self.next_info_pos += 8;
    }

    fn add_info_str(&mut self, text: &'static str) {
        self.add_str(0.0, self.next_info_pos as f32, text);
        self.next_info_pos += 8;
    }
}

pub(super) fn main(args: &AsepriteCommonArgs) -> anyhow::Result<()> {
    let file = super::load_file(args)?;

    println!("File: {}", args.path.display());

    let sdl3 = SDL3Wrapper::init().context("failed to init SDL3Wrapper")?;

    log::debug!("SDL3 API is {sdl3:#?}");

    let window = sdl3.create_window().context("failed to create window")?;

    window
        .set_resizeable(true)
        .context("failed to make window resizable")?;

    log::debug!("The window is: {window:#?}");

    let renderer = window
        .create_renderer()
        .context("failed to create renderer")?;

    renderer
        .set_vsync(SDL3VSyncType::EveryRefresh)
        .context("failed to enable VSync for renderer")?;

    log::debug!("The renderer is: {renderer:#?}");

    let events = sdl3.get_event_provider();

    log::debug!("The event provider is: {events:#?}");

    let image_surface = sdl3
        .create_surface(
            file.header.width as i32,
            file.header.height as i32,
            SDL3PixelFormat::RGBA32,
        )
        .context("failed to create SDL3 surface for Aseprite image rendering")?;

    log::debug!("Image surface: {image_surface:#?}");

    let current_aseprite_frame = 0;

    for (chunk_num, chunk) in file.frames[current_aseprite_frame]
        .chunks
        .iter()
        .enumerate()
    {
        if let AsepriteFrameChunkData::Cel { x, y, ref data, .. } = chunk.data {
            match data {
                AsepriteCelData::CompressedImage {
                    width,
                    height,
                    pixel_data,
                } => {
                    let mut pixel_data_raw = Vec::new();

                    let mut decoder = ZlibDecoder::new(&pixel_data[..]);

                    decoder.read_to_end(&mut pixel_data_raw).with_context(|| {
                        format!("failed to decompress pixel data, frame #{current_aseprite_frame} chunk #{chunk_num}")
                    })?;

                    image_surface
                        .write_pixels(
                            &pixel_data_raw,
                            *width as i32,
                            *height as i32,
                            SDL3PixelFormat::RGBA32,
                            x as i32,
                            y as i32,
                        )
                        .with_context(|| {
                            format!(
                                "failed to write pixels onto surface, frame #{current_aseprite_frame} chunk #{chunk_num}"
                            )
                        })?;
                }
                _other => todo!(),
            }
        }
    }

    let image_texture = renderer
        .create_texture_from_surface(&image_surface)
        .context("failed to create texture for image's surface")?;

    log::info!("Starting loop");

    struct ViewState<'s, 'w, 'r> {
        renderer: Renderer<'s, 'w>,
        events: SDL3EventProvider<'s>,
        debug: Debug,
        image_texture: Texture<'s, 'w, 'r>,
    }

    main_loop::run_loop(
        MainLoopConfig::default(),
        MainLoopCallbacks {
            init_func: || {
                Ok(ViewState {
                    renderer,
                    debug: Debug::default(),
                    events,
                    image_texture,
                })
            },
            event_func: |es: &mut ViewState, ls: &mut LoopState| {
                while let Some(event) = es.events.get_event() {
                    match event {
                        SmgnEvent::Quit => ls.should_quit = true,
                    }
                }

                Ok(())
            },
            update_func: |_es: &mut ViewState, _ls: &mut LoopState, _delta: f32| Ok(()),
            render_func: |es: &mut ViewState, ls: &mut LoopState, _delta: f32| {
                let output_size = es
                    .renderer
                    .get_current_output_size()
                    .context("failed to get renderer's output size")?;

                es.debug.add_info_string(format!("Frame #{}", ls.frame_num));
                es.debug.add_info_string(format!("FPS: {}", ls.fps));
                es.debug
                    .add_info_string(format!("Frame time: {}", ls.frame_delta));
                es.debug
                    .add_info_string(format!("Renderer current output size: {output_size:?}"));
                es.debug
                    .add_info_str("Это тестовый текст не в ASCII кодировке");

                let output_center = output_size / 2;

                es.debug.add_str(
                    output_center.w as f32,
                    output_center.h as f32,
                    "Renderer center",
                );

                es.renderer
                    .render_start(67, 67, 67)
                    .context("failed to start rendering")?;

                es.renderer
                    .render_texture(
                        &es.image_texture,
                        (output_center - image_surface.dimensions() / 2).into(),
                    )
                    .context("failed to render image's texture")?;

                es.renderer
                    .set_draw_color(255, 255, 255, 255)
                    .context("failed to set renderer draw color to white")?;

                es.debug
                    .render(&es.renderer)
                    .context("failed to render debug strings")?;

                es.renderer
                    .render_finish()
                    .context("failed to finish rendering")?;

                Ok(())
            },
            frame_end_func: |es: &mut ViewState, _ls: &mut LoopState| {
                es.debug.clear();

                Ok(())
            },
        },
    )
    .context("failed to run main loop")?;

    log::info!("Finishing...");

    Ok(())
}
