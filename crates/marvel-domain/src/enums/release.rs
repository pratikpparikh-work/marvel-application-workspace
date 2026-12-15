use serde::{Deserialize, Serialize};

macro_rules! string_enum {
    ($name:ident, $label:literal, { $($variant:ident => $text:literal),+ $(,)? }) => {
        impl $name {
            pub fn as_str(&self) -> &'static str {
                match self {
                    $(Self::$variant => $text,)+
                }
            }

            pub fn all() -> &'static [Self] {
                &[$(Self::$variant),+]
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl std::str::FromStr for $name {
            type Err = String;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s.trim().to_lowercase().as_str() {
                    $($text => Ok(Self::$variant),)+
                    _ => Err(format!("invalid {}: {}", $label, s)),
                }
            }
        }
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReleaseKind {
    Comic,
    Movie,
}

string_enum!(ReleaseKind, "release kind", { Comic => "comic", Movie => "movie" });

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ReleaseStatus {
    #[default]
    Released,
    Announced,
    Cancelled,
}

string_enum!(ReleaseStatus, "release status", {
    Released => "released",
    Announced => "announced",
    Cancelled => "cancelled",
});

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SyncState {
    #[default]
    Ok,
    Pending,
    NeedsReview,
    Stale,
}

string_enum!(SyncState, "sync state", {
    Ok => "ok",
    Pending => "pending",
    NeedsReview => "needs_review",
    Stale => "stale",
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_kind_round_trips() {
        for kind in ReleaseKind::all() {
            assert_eq!(kind.as_str().parse::<ReleaseKind>().unwrap(), *kind);
        }
        assert!("film".parse::<ReleaseKind>().is_err());
        assert_eq!(
            " Movie ".parse::<ReleaseKind>().unwrap(),
            ReleaseKind::Movie
        );
    }

    #[test]
    fn sync_state_uses_snake_case() {
        assert_eq!(SyncState::NeedsReview.as_str(), "needs_review");
        assert_eq!(
            serde_json::to_string(&SyncState::NeedsReview).unwrap(),
            "\"needs_review\""
        );
        assert_eq!(
            "needs_review".parse::<SyncState>().unwrap(),
            SyncState::NeedsReview
        );
    }

    #[test]
    fn status_defaults_to_released() {
        assert_eq!(ReleaseStatus::default(), ReleaseStatus::Released);
        assert_eq!(
            "cancelled".parse::<ReleaseStatus>().unwrap(),
            ReleaseStatus::Cancelled
        );
    }
}
