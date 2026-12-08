use marvel_core::Id;
use marvel_domain::Favorite;

#[tokio::test]
async fn test_favorite_creation() {
    let user_id = Id::new();
    let character_id = Id::new();
    let favorite = Favorite::new(user_id, character_id);

    assert_eq!(favorite.user_id, user_id);
    assert_eq!(favorite.character_id, character_id);
}
