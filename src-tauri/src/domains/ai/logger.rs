pub struct AgentLogger {
    agent_name: &'static str,
}

impl AgentLogger {
    pub fn new(agent_name: &'static str) -> Self {
        Self { agent_name }
    }

    pub fn info(&self, message: &str) {
        log::info!("[agent:{}] {message}", self.agent_name);
    }

    pub fn warn(&self, message: &str) {
        log::warn!("[agent:{}] {message}", self.agent_name);
    }
}
