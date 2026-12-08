use std::path::Path;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct CatalogEntry {
    pub id: String,
    pub name: String,
    pub publisher: String,
}

#[derive(Debug, Deserialize)]
pub struct CharacterCatalog {
    pub characters: Vec<CatalogEntry>,
}

impl CharacterCatalog {
    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let catalog: CharacterCatalog = serde_json::from_str(&content)?;
        Ok(catalog)
    }

    pub fn from_embedded() -> Result<Self, Box<dyn std::error::Error>> {
        let content = include_str!("../assets/marvel_characters.json");
        let characters: Vec<CatalogEntry> = serde_json::from_str(content)?;
        Ok(CharacterCatalog { characters })
    }

    pub fn marvel_characters(&self) -> Vec<&CatalogEntry> {
        self.characters
            .iter()
            .filter(|c| c.publisher.to_lowercase() == "marvel")
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_catalog_from_embedded() {
        let catalog = CharacterCatalog::from_embedded().unwrap();
        assert!(!catalog.characters.is_empty());
    }

    #[test]
    fn test_catalog_marvel_filter() {
        let catalog = CharacterCatalog::from_embedded().unwrap();
        let marvel = catalog.marvel_characters();
        assert!(!marvel.is_empty());
        assert!(marvel.iter().all(|c| c.publisher == "Marvel"));
    }

    #[test]
    fn test_catalog_entry_fields() {
        let catalog = CharacterCatalog::from_embedded().unwrap();
        let spider_man = catalog
            .characters
            .iter()
            .find(|c| c.name == "Spider-Man")
            .expect("Spider-Man should be in catalog");
        assert_eq!(spider_man.id, "173");
        assert_eq!(spider_man.publisher, "Marvel");
    }

    #[test]
    fn test_catalog_known_characters() {
        let catalog = CharacterCatalog::from_embedded().unwrap();
        let names: Vec<&str> = catalog.characters.iter().map(|c| c.name.as_str()).collect();
        assert!(names.contains(&"Spider-Man"));
        assert!(names.contains(&"Iron Man"));
        assert!(names.contains(&"Thor"));
        assert!(names.contains(&"Wolverine"));
        assert!(names.contains(&"Deadpool"));
    }
}
