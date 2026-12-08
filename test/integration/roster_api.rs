use marvel_core::Id;
use marvel_domain::CustomRoster;

#[tokio::test]
async fn test_roster_creation() {
    let user_id = Id::new();
    let roster = CustomRoster::new(user_id, "My Team".to_string());

    assert_ne!(roster.id, Id::nil());
    assert_eq!(roster.user_id, user_id);
    assert_eq!(roster.name, "My Team");
}
