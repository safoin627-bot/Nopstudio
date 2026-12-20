#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayState {
    Edit,
    Play,
    Paused,
}

#[derive(Debug, Clone)]
pub struct TweenJob {
    pub target_name: String,
    pub property: String,
    pub elapsed: f32,
    pub duration: f32,
}

pub struct SimulationRuntime {
    pub state: PlayState,
    pub sim_time: f64,
    pub tweens: Vec<TweenJob>,
    pub output_log: Vec<String>,
}

impl Default for SimulationRuntime {
    fn default() -> Self {
        Self {
            state: PlayState::Edit,
            sim_time: 0.0,
            tweens: Vec::new(),
            output_log: vec!["[Info] Nopsistudio ready (Edit mode)".into()],
        }
    }
}

impl SimulationRuntime {
    pub fn step(&mut self, dt: f32) {
        if self.state != PlayState::Play {
            return;
        }
        self.sim_time += dt as f64;
        for t in &mut self.tweens {
            t.elapsed = (t.elapsed + dt).min(t.duration);
        }
        self.tweens.retain(|t| t.elapsed < t.duration);
    }
}
