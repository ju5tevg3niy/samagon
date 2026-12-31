use std::thread;
use std::time::Duration;
use std::time::Instant;

use anyhow::Context;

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

pub struct MainLoopCallbacks<I, E, U, R, F> {
    pub init_func: I,
    pub event_func: E,
    pub update_func: U,
    pub render_func: R,
    pub frame_end_func: F,
}

pub struct MainLoopConfig {
    pub fps_update: u16,
    pub fps_limit: u16,
}

impl Default for MainLoopConfig {
    fn default() -> Self {
        Self {
            fps_update: 32,
            fps_limit: 0,
        }
    }
}

pub struct LoopState {
    pub frame_num: u64,
    pub frame_delta: f32,
    pub global_time: f32,
    pub fps: u32,
    pub should_quit: bool,
    pub time_start: Instant,
    pub config: MainLoopConfig,
}

pub fn run_loop<I, E, U, R, S, F>(
    config: MainLoopConfig,
    callbacks: MainLoopCallbacks<I, E, U, R, F>,
) -> anyhow::Result<()>
where
    I: FnOnce() -> anyhow::Result<S>,
    E: Fn(&mut S, &mut LoopState) -> anyhow::Result<()>,
    U: Fn(&mut S, &mut LoopState, f32) -> anyhow::Result<()>,
    R: Fn(&mut S, &mut LoopState, f32) -> anyhow::Result<()>,
    F: Fn(&mut S, &mut LoopState) -> anyhow::Result<()>,
{
    let time_start = Instant::now();
    let mut time_current = time_start;
    let mut time_previous = time_start;

    let mut fps_counter = FPSCounter::new(time_start + Duration::from_secs(1));

    let mut state = LoopState {
        frame_num: Default::default(),
        frame_delta: Default::default(),
        global_time: Default::default(),
        should_quit: Default::default(),
        fps: Default::default(),
        time_start,
        config,
    };

    let mut external_state = (callbacks.init_func)().context("failed to init")?;

    let mut lag = 0.0;

    log::info!("Main loop start");

    loop {
        let secs_per_update = 1.0 / state.config.fps_update as f32;

        state.frame_delta = (time_current - time_previous).as_secs_f32();
        state.global_time = time_start.elapsed().as_secs_f32();
        state.fps = fps_counter.get_fps();

        lag += state.frame_delta;

        log::trace!(
            "Frame #{}, global: {:.3}, delta: {:.6}, lag: {lag:.6}",
            state.frame_num,
            state.global_time,
            state.frame_delta,
        );

        (callbacks.event_func)(&mut external_state, &mut state)
            .context("failed to process events")?;

        if state.should_quit {
            break;
        }

        let update_start = Instant::now();

        while lag >= secs_per_update {
            (callbacks.update_func)(&mut external_state, &mut state, secs_per_update)
                .context("failed to update")?;

            lag -= secs_per_update;

            if update_start.elapsed().as_secs() >= 1 {
                log::warn!("Update takes too long! Resetting lag to 0.0");
                lag = 0.0;
                break;
            }
        }

        (callbacks.render_func)(&mut external_state, &mut state, lag)
            .context("failed to render frame")?;

        if state.should_quit {
            break;
        }

        if state.config.fps_limit != 0 {
            let secs_per_frame = 1.0 / state.config.fps_limit as f32;

            let time_next_estimate = time_current + Duration::from_secs_f32(secs_per_frame);

            let sleep_duration = time_next_estimate.saturating_duration_since(Instant::now());

            thread::sleep(sleep_duration);
        }

        state.frame_num += 1;

        time_previous = time_current;

        time_current = Instant::now();

        (callbacks.frame_end_func)(&mut external_state, &mut state)
            .context("failed to execute frame end callback")?;

        fps_counter.step(time_current);
    }

    log::info!("Main loop end");

    Ok(())
}
