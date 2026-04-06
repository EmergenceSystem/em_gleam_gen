use aleph_syntax_tree::syntax::AlephTree;
use em_filter::{async_trait, AgentConfig, EmFilterError, Filter, FilterRunner};
use serde_json::{json, Value};

struct GleamGenAGent;

#[async_trait]
impl Filter for GleamGenAGent {
    async fn handle(&mut self, body: &str) -> Result<Value, EmFilterError> {
        tracing::info!(len = body.len(), "generating gleam code");

        let embryo: Value = serde_json::from_str(body)?;
        let tree: AlephTree = serde_json::from_value(embryo["properties"]["tree"].clone())?;
        let source_lang = embryo["properties"]["source_language"]
            .as_str()
            .unwrap_or("unknown")
            .to_string();

        let code = gleamgen::generate(tree);

        tracing::info!(source_lang = %source_lang, "generated gleam code");

        Ok(json!([{
            "type": "code",
            "properties": {
                "language": "gleam",
                "source_language": source_lang,
                "content": code
            }
        }]))
    }

    fn capabilities(&self) -> Vec<String> {
        vec!["generator".into(), "gleam".into()]
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    FilterRunner::new("em_gleam_gen", GleamGenAGent, AgentConfig::default())
        .run()
        .await
        .unwrap();
}
