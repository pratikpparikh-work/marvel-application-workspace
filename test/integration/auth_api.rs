use marvel_core::Id;
use marvel_domain::enums::Role;
use marvel_domain::value_objects::Email;
use marvel_domain::User;

#[tokio::test]
async fn test_user_creation() {
    let email = Email::new("test@example.com").unwrap();
    let user = User::new(email, "hashed_password".to_string(), Role::User);

    assert_ne!(user.id, Id::nil());
    assert_eq!(user.email.as_str(), "test@example.com");
    assert_eq!(user.role, Role::User);
    assert!(user.is_admin() == false);
}
