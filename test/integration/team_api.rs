use marvel_core::Id;
use marvel_domain::Team;

#[tokio::test]
async fn test_team_creation() {
    let team = Team::new("Avengers".to_string(), Some("Earth's mightiest heroes".to_string()));

    assert_ne!(team.id, Id::nil());
    assert_eq!(team.name, "Avengers");
    assert_eq!(team.description.as_deref(), Some("Earth's mightiest heroes"));
}
