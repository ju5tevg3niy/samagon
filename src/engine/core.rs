use std::fmt;
use std::rc::Rc;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use anyhow::Context;
use samagon_safevec::GenIdx;

use crate::engine::ecs::World;
use crate::math::Vec2f;

use super::sdl3::SDL3RendererWrapper;
use super::sdl3::SDL3Wrapper;

#[derive(Debug)]
pub struct SmgnEngineConfig {
    pub fps_update: u16,
    pub fps_limit: u16,
}

impl Default for SmgnEngineConfig {
    fn default() -> Self {
        Self {
            fps_limit: 60,
            fps_update: 32,
        }
    }
}

#[derive(Debug)]
pub struct SmgnEngineDependencies<'ep, 'rp, E, R> {
    event_provider: &'ep mut E,
    renderer: &'rp mut R,
}

pub struct SmgnEngine<'ep, 'rp, E, R>
where
    E: SmgnEventProvider,
    R: SmgnRenderer,
{
    should_quit: bool,
    global_time: f32,
    frame_num: u64,
    deps: SmgnEngineDependencies<'ep, 'rp, E, R>,
    config: SmgnEngineConfig,
    world: World<R>,
    root: Option<GenIdx>,
}

impl<'ep, 'rp, E, R> SmgnEngine<'ep, 'rp, E, R>
where
    E: SmgnEventProvider,
    R: SmgnRenderer,
{
    pub fn new(config: SmgnEngineConfig, deps: SmgnEngineDependencies<'ep, 'rp, E, R>) -> Self {
        Self {
            should_quit: false,
            global_time: 0.0,
            frame_num: 0,
            config,
            deps,
            world: Default::default(),
            root: Default::default(),
        }
    }

    pub fn process_events(&mut self) -> anyhow::Result<()> {
        while let Some(event) = self.deps.event_provider.get_event() {
            match event {
                SmgnEvent::Quit => {
                    self.should_quit = true;
                }
            }
        }

        Ok(())
    }

    pub fn run(&mut self) -> anyhow::Result<()> {
        log::info!("Filling world!");

        self.root = Some(fill(&mut self.world, &mut self.deps).context("failed to fill world")?);

        let time_start = Instant::now();
        let mut time_current = time_start;
        let mut time_previous = time_start;

        let mut lag = 0.0;

        log::info!("Main loop start");

        loop {
            let secs_per_update = 1.0 / self.config.fps_update as f32;

            let frame_delta = (time_current - time_previous).as_secs_f32();

            lag += frame_delta;

            self.global_time = time_start.elapsed().as_secs_f32();

            log::trace!(
                "Frame #{}, global: {:.3}, delta: {frame_delta:.6}, lag: {lag:.6}",
                self.frame_num,
                self.global_time
            );

            self.process_events().context("failed to process events")?;

            if self.should_quit {
                break;
            }

            let update_start = Instant::now();

            while lag >= secs_per_update {
                self.update(secs_per_update)
                    .context("failed to update engine state")?;

                lag -= secs_per_update;

                if update_start.elapsed().as_secs() >= 1 {
                    log::warn!("Update takes too long! Resetting lag to 0.0");
                    lag = 0.0;
                    break;
                }
            }

            self.render(lag).context("failed to render frame")?;

            if self.should_quit {
                break;
            }

            if self.config.fps_limit != 0 {
                let secs_per_frame = 1.0 / self.config.fps_limit as f32;

                let time_next_estimate = time_current + Duration::from_secs_f32(secs_per_frame);

                let sleep_duration = time_next_estimate.saturating_duration_since(Instant::now());

                thread::sleep(sleep_duration);
            }

            self.frame_num += 1;

            time_previous = time_current;

            time_current = Instant::now();
        }

        log::info!("Main loop end");

        Ok(())
    }

    fn update(&mut self, delta_time: f32) -> anyhow::Result<()> {
        log::trace!("Update! delta: {delta_time:.6}");

        Ok(())
    }

    fn render(&mut self, delta_time: f32) -> anyhow::Result<()> {
        log::trace!("Render! delta: {delta_time:.6}");

        let t = self.global_time;

        let r = ((t * 1.0 + 2.0).sin() + 1.0) / 2.0 * 255.0;
        let g = ((t * 3.0 + 123.0).sin() + 1.0) / 2.0 * 255.0;
        let b = ((t * 2.0 + 67.0).sin() + 1.0) / 2.0 * 255.0;

        self.deps
            .renderer
            .render_start(r as u8, g as u8, b as u8)
            .context("failed to start rendering")?;

        self.deps
            .renderer
            .render_finish()
            .context("failed to finish rendering")?;

        Ok(())
    }

    pub fn set_fps_limit(&mut self, limit: u16) {
        self.config.fps_limit = limit;
    }
}

fn fill<E, R>(
    world: &mut World<R>,
    deps: &mut SmgnEngineDependencies<'_, '_, E, R>,
) -> anyhow::Result<GenIdx>
where
    E: SmgnEventProvider,
    R: SmgnRenderer,
{
    let new_entity = world.create();

    *world.textures.get_mut(new_entity).unwrap() = Some(super::ecs::TextureComponent {
        handle: deps
            .renderer
            .load_texture_from_file("misc/test_data/test_project2026/assets/test_guy.png")
            .context("failed to load texture")?,
    });

    *world.position2d.get_mut(new_entity).unwrap() = Some(super::ecs::Position2DComponent {
        pos: Vec2f::new(2.0, 2.0),
    });

    Ok(new_entity)
}

#[derive(Debug)]
pub enum SmgnEvent {
    Quit,
}

pub trait SmgnEventProvider {
    fn get_event(&mut self) -> Option<SmgnEvent>;
}

pub trait SmgnRenderer {
    type TextureHandle: fmt::Debug;

    fn render_start(&mut self, r: u8, g: u8, b: u8) -> anyhow::Result<()>;

    fn render_finish(&mut self) -> anyhow::Result<()>;

    fn load_texture_from_file(&mut self, path: &str) -> anyhow::Result<Rc<Self::TextureHandle>>;

    fn render_texture(&mut self, texture: &Self::TextureHandle) -> anyhow::Result<()>;
}

pub fn run_engine_sdl3(config: SmgnEngineConfig) -> anyhow::Result<()> {
    let sdl3 = SDL3Wrapper::init().context("failed to init SDL3Wrapper")?;

    let window = sdl3.create_window().context("failed to create window")?;

    log::debug!("The window is: {window:#?}");

    let mut renderer = window
        .create_renderer()
        .context("failed to create renderer")?;

    log::debug!("The renderer is: {renderer:#?}");

    let mut events = sdl3.get_event_provider();

    log::debug!("The event provider is: {events:#?}");

    let mut rwrapper = SDL3RendererWrapper::new(&mut renderer);
    let mut engine = SmgnEngine::new(
        config,
        SmgnEngineDependencies {
            event_provider: &mut events,
            renderer: &mut rwrapper,
        },
    );

    engine.run()
}

#[cfg(test)]
mod test {
    use super::*;

    use std::collections::VecDeque;

    struct NullRenderer;

    impl SmgnRenderer for NullRenderer {
        type TextureHandle = ();

        fn render_start(&mut self, _r: u8, _g: u8, _b: u8) -> anyhow::Result<()> {
            Ok(())
        }

        fn render_finish(&mut self) -> anyhow::Result<()> {
            Ok(())
        }

        fn load_texture_from_file(
            &mut self,
            _path: &str,
        ) -> anyhow::Result<Rc<Self::TextureHandle>> {
            Ok(Rc::new(()))
        }

        fn render_texture(&mut self, _texture: &Self::TextureHandle) -> anyhow::Result<()> {
            Ok(())
        }
    }

    struct TestEventQueueProvider(VecDeque<SmgnEvent>);

    impl SmgnEventProvider for TestEventQueueProvider {
        fn get_event(&mut self) -> Option<SmgnEvent> {
            self.0.pop_front()
        }
    }

    #[test]
    fn quit_event() {
        let mut event_queue = TestEventQueueProvider([SmgnEvent::Quit].into());

        let mut null_renderer = NullRenderer;

        let mut engine = SmgnEngine::new(
            SmgnEngineConfig::default(),
            SmgnEngineDependencies {
                event_provider: &mut event_queue,
                renderer: &mut null_renderer,
            },
        );

        assert!(!engine.should_quit);

        engine.process_events().unwrap();

        assert!(engine.should_quit);
    }
}
