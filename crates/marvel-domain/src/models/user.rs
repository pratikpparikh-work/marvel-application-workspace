use serde::{Deserialize, Serialize};

use crate::enums::Role;
use crate::value_objects::Email;
use marvel_core::{Id, Timestamp};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Id,
    pub email: Email,
    pub password_hash: String,
    pub role: Role,
    pub timestamps: Timestamp,
}

impl User {
    pub fn new(email: Email, password_hash: String, role: Role) -> Self {
        Self {
            id: Id::new(),
            email,
            password_hash,
            role,
            timestamps: Timestamp::now(),
        }
    }

    pub fn with_id(
        id: Id,
        email: Email,
        password_hash: String,
        role: Role,
        timestamps: Timestamp,
    ) -> Self {
        Self {
            id,
            email,
            password_hash,
            role,
            timestamps,
        }
    }

    pub fn update_email(&mut self, email: Email) {
        self.email = email;
        self.timestamps.touch();
    }

    pub fn update_role(&mut self, role: Role) {
        self.role = role;
        self.timestamps.touch();
    }

    pub fn update_password_hash(&mut self, password_hash: String) {
        self.password_hash = password_hash;
        self.timestamps.touch();
    }

    pub fn is_admin(&self) -> bool {
        self.role.is_admin()
    }

    pub fn is_moderator_or_above(&self) -> bool {
        self.role.is_moderator_or_above()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_user() -> User {
        User::new(
            Email::new("test@example.com").unwrap(),
            "$argon2id$hash".to_string(),
            Role::User,
        )
    }

    #[test]
    fn test_user_new() {
        let user = make_user();
        assert_ne!(user.id, Id::nil());
        assert_eq!(user.email.as_str(), "test@example.com");
        assert_eq!(user.role, Role::User);
    }

    #[test]
    fn test_user_update_email() {
        let mut user = make_user();
        user.update_email(Email::new("new@example.com").unwrap());
        assert_eq!(user.email.as_str(), "new@example.com");
    }

    #[test]
    fn test_user_update_role() {
        let mut user = make_user();
        user.update_role(Role::Admin);
        assert!(user.is_admin());
    }

    #[test]
    fn test_user_is_admin() {
        let user = make_user();
        assert!(!user.is_admin());
    }

    #[test]
    fn test_user_is_moderator_or_above() {
        let user = make_user();
        assert!(!user.is_moderator_or_above());
    }

    #[test]
    fn test_user_serde() {
        let user = make_user();
        let json = serde_json::to_string(&user).unwrap();
        let deserialized: User = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.email, user.email);
    }
}
