use crate::error::{JeanneError, Result};
use crate::models::NoteFrontmatter;
use gray_matter::{Matter, engine::YAML};

/// Parse le contenu brut d'une note Markdown et sépare le frontmatter YAML du corps Markdown.
pub fn parse_markdown(content: &str) -> Result<(NoteFrontmatter, String)> {
    let matter = Matter::<YAML>::new();

    match matter.parse::<NoteFrontmatter>(content) {
        Ok(parsed) => {
            let raw_body = if parsed.data.is_none()
                && parsed.matter.is_empty()
                && parsed.content.is_empty()
                && !parsed.orig.is_empty()
            {
                parsed.orig
            } else {
                parsed.content
            };
            let body = raw_body.trim_start_matches(['\r', '\n']).to_string();
            Ok((parsed.data.unwrap_or_default(), body))
        }
        Err(err) => Err(JeanneError::Frontmatter(format!(
            "Échec de désérialisation du frontmatter YAML dans la note : {err}"
        ))),
    }
}
