//! Coordinator-owned feedback lifetime, independent of player-facing wording.

#[derive(Clone, Debug, Default)]
pub struct Feedback {
    message: String,
    remaining: Option<f32>,
    latest_outcome: String,
}

impl Feedback {
    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn latest_outcome(&self) -> &str {
        &self.latest_outcome
    }

    pub fn is_error(&self) -> bool {
        self.remaining.is_none() && !self.message.is_empty()
    }

    pub fn receipt(&mut self, message: impl Into<String>) {
        self.notice(message);
        self.latest_outcome.clone_from(&self.message);
    }

    pub fn notice(&mut self, message: impl Into<String>) {
        self.message = message.into();
        self.remaining = Some(4.0);
    }

    /// Keep a failed action understandable until another result or phase replaces it.
    pub fn error(&mut self, message: impl Into<String>) {
        self.message = message.into();
        self.remaining = None;
        self.latest_outcome.clone_from(&self.message);
    }

    pub fn clear(&mut self) {
        self.message.clear();
        self.remaining = None;
    }

    pub fn update(&mut self, dt: f32, suspended: bool) {
        if suspended {
            return;
        }
        if let Some(remaining) = &mut self.remaining {
            *remaining = (*remaining - dt.max(0.0)).max(0.0);
            if *remaining == 0.0 {
                self.clear();
            }
        }
    }
}
