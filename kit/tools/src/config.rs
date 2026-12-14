use serde::Deserialize;
use std::path::PathBuf;
pub struct WorkspacePaths {
    pub root: PathBuf,
    pub profile: ProfileConfig,
    pub kb_root: PathBuf,
}
impl WorkspacePaths {
    pub fn kb_dir(&self) -> PathBuf {
        self.root.join(&self.kb_root)
    }
}
#[derive(Deserialize)]
pub struct ProfileConfig {
    pub profile: Metadata,
    pub non_knowledge_files: Plain,
    pub frontmatter: Keys,
}
#[derive(Deserialize)]
pub struct Metadata {
    pub okf_version: String,
}
#[derive(Deserialize)]
pub struct Plain {
    pub index_name: String,
    pub root_plain: Vec<String>,
}
#[derive(Deserialize)]
pub struct Keys {
    pub canonical_keys: Vec<String>,
    pub required_keys: Vec<String>,
    pub human_actor_prefix: String,
    pub statuses: Vec<String>,
}
