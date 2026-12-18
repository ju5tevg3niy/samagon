use std::io::Read;
use std::time::Duration;
use std::time::Instant;

use anyhow::Context;
use flate2::read::ZlibDecoder;

use samagon_aseprite::AsepriteCelData;
use samagon_aseprite::AsepriteFrameChunkData;

use crate::cli::AsepriteCommonArgs;
use crate::engine::events::SmgnEvent;
use crate::engine::events::SmgnEventProvider;
use crate::engine::sdl3::Renderer;
use crate::engine::sdl3::SDL3PixelFormat;
use crate::engine::sdl3::SDL3VSyncType;
use crate::engine::sdl3::SDL3Wrapper;

#[derive(Default)]
struct DebugStrings {
    strings: Vec<(f32, f32, String)>,
    strs: Vec<(f32, f32, &'static str)>,
    next_info_pos: u16,
}

impl DebugStrings {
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

struct FPSCounter {
    update_in: Instant,
    counter: u32,
    current_fps: u32,
}

impl FPSCounter {
    fn new(update_in: Instant) -> Self {
        Self {
            update_in,
            counter: 0,
            current_fps: 0,
        }
    }

    fn get_fps(&self) -> u32 {
        self.current_fps
    }

    fn step(&mut self, time_current: Instant) {
        self.counter += 1;
        if time_current >= self.update_in {
            self.current_fps = self.counter;
            self.counter = 0;
            self.update_in += Duration::from_secs(1);
        }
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

    let mut output_size = renderer
        .get_current_output_size()
        .context("failed to get renderer's output size")?;

    log::debug!("Renderer's output size: {output_size:#?}");

    let mut events = sdl3.get_event_provider();

    log::debug!("The event provider is: {events:#?}");

    let image_surface = sdl3
        .create_surface(
            file.header.width.0 as i32,
            file.header.height.0 as i32,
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
                            width.0 as i32,
                            height.0 as i32,
                            SDL3PixelFormat::RGBA32,
                            x.0 as i32,
                            y.0 as i32,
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

    let mut run_loop = true;

    let time_start = Instant::now();
    let mut time_current = time_start;
    let mut time_previous = time_start;
    let mut frame_num = 0;
    let mut fps_counter = FPSCounter::new(time_start + Duration::from_secs(1));

    let mut debug_strings = DebugStrings::default();

    log::info!("Starting loop");

    while run_loop {
        let frame_delta = (time_current - time_previous).as_secs_f32();

        log::trace!("Frame #{frame_num}, delta: {frame_delta:.6}");

        output_size = renderer
            .get_current_output_size()
            .context("failed to get renderer's output size")?;

        debug_strings.add_info_string(format!("Frame #{frame_num}"));
        debug_strings.add_info_string(format!("FPS: {}", fps_counter.get_fps()));
        debug_strings.add_info_string(format!("Frame time: {frame_delta}"));
        debug_strings.add_info_string(format!("Renderer current output size: {output_size:?}"));
        debug_strings.add_info_str("Это тестовый текст не в ASCII кодировке");

        while let Some(event) = events.get_event() {
            match event {
                SmgnEvent::Quit => run_loop = false,
            }
        }

        let output_center = output_size / 2;

        debug_strings.add_str(
            output_center.w as f32,
            output_center.h as f32,
            "Renderer center",
        );

        renderer
            .render_start(80, 80, 80)
            .context("failed to start rendering")?;

        renderer
            .render_texture(
                &image_texture,
                (output_center - image_surface.dimensions() / 2).into(),
            )
            .context("failed to render image's texture")?;

        renderer
            .set_draw_color(255, 255, 255, 255)
            .context("failed to set renderer draw color to white")?;

        debug_strings
            .render(&renderer)
            .context("failed to render debug strings")?;

        renderer
            .render_finish()
            .context("failed to finish rendering")?;

        debug_strings.clear();

        frame_num += 1;
        time_previous = time_current;
        time_current = Instant::now();
        fps_counter.step(time_current);
    }

    log::info!("Finishing...");

    Ok(())
}
