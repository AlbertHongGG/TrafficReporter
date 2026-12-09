use crate::domains::ai::agents::evidence_curator::EvidenceCuratorAgent;
use crate::domains::ai::agents::video_event_locator::VideoEventLocatorAgent;
use crate::domains::ai::agents::AgentRuntime;
use crate::domains::ai::config::AiSettings;
use crate::domains::ai::providers::registry::ProviderRegistry;
use crate::domains::ai::providers::ProviderError;

pub struct AgentRegistry;

impl AgentRegistry {
    pub fn create_video_event_locator(
        settings: &AiSettings,
    ) -> Result<VideoEventLocatorAgent, ProviderError> {
        let runtime = Self::build_runtime("video_event_locator", settings)?;
        Ok(VideoEventLocatorAgent::new(runtime))
    }

    pub fn create_evidence_curator(
        settings: &AiSettings,
    ) -> Result<EvidenceCuratorAgent, ProviderError> {
        let runtime = Self::build_runtime("evidence_curator", settings)?;
        Ok(EvidenceCuratorAgent::new(runtime))
    }

    fn build_runtime(
        agent_name: &'static str,
        settings: &AiSettings,
    ) -> Result<AgentRuntime, ProviderError> {
        let (provider_type, model) = settings.resolve_for_agent(agent_name);
        let provider = ProviderRegistry::create(&provider_type, &model, settings)?;
        Ok(AgentRuntime::new(agent_name, provider, settings))
    }
}
