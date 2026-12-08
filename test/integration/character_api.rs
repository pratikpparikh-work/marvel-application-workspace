use marvel_core::Id;
use marvel_domain::enums::{Alignment, Status};
use marvel_domain::value_objects::{Alias, RealName};
use marvel_domain::Character;

#[tokio::test]
async fn test_character_create_and_get() {
    let alias = Alias::new("Test Hero").unwrap();
    let real_name = RealName::new("Test Person").unwrap();
    let character = Character::new(
        alias,
        real_name,
        Some("A test character".to_string()),
        Alignment::Hero,
        Status::Active,
        None,
    );

    assert_ne!(character.id, Id::nil());
    assert_eq!(character.alias.as_str(), "Test Hero");
    assert_eq!(character.real_name.as_str(), "Test Person");
    assert_eq!(character.alignment, Alignment::Hero);
    assert_eq!(character.status, Status::Active);
}
