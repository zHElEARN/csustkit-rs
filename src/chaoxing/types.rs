use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::WebVpnError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(
    feature = "uniffi",
    derive(uniffi::Record),
    uniffi(name = "ChaoxingProfile")
)]
pub struct Profile {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "uniffi",
    derive(uniffi::Enum),
    uniffi(name = "ChaoxingAssignmentStatus")
)]
pub enum AssignmentStatus {
    Unsubmitted,
    PendingReview,
    Completed,
    Custom { name: String },
}

impl AssignmentStatus {
    pub const ALL: [Self; 3] = [Self::Unsubmitted, Self::PendingReview, Self::Completed];

    pub fn display_name(&self) -> &str {
        match self {
            Self::Unsubmitted => "未提交",
            Self::PendingReview => "待批阅",
            Self::Completed => "已完成",
            Self::Custom { name } => name,
        }
    }

    pub(super) fn from_display_name(name: &str) -> Self {
        let name = name.trim();
        Self::ALL
            .into_iter()
            .find(|status| status.display_name() == name)
            .unwrap_or_else(|| Self::Custom {
                name: name.to_owned(),
            })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "uniffi",
    derive(uniffi::Record),
    uniffi(name = "ChaoxingAssignment")
)]
pub struct Assignment {
    pub title: String,
    pub status: AssignmentStatus,
    pub course_name: String,
    /// 根据页面显示的剩余时间推算。页面未提供剩余时间时为空。
    pub deadline: Option<DateTime<Utc>>,
    /// 图标资源的原始链接。
    pub icon_url: Url,
    /// 作业详情链接，WebVPN 模式下需要对应的登录会话。
    pub detail_url: Url,
}

impl Assignment {
    pub fn is_completed(&self) -> bool {
        match &self.status {
            AssignmentStatus::Completed => true,
            AssignmentStatus::Custom { name } => name == "已互评",
            _ => false,
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Error), uniffi(flat_error))]
pub enum ChaoxingError {
    #[error("获取学习通个人信息失败: {0}")]
    ProfileRetrievalFailed(String),
    #[error("获取学习通作业失败: {0}")]
    AssignmentsRetrievalFailed(String),
    #[error("学习通未登录")]
    NotLoggedIn,
    #[error(transparent)]
    Network(#[from] reqwest::Error),
    #[error("处理学习通作业的 WebVPN 链接失败: {0}")]
    WebVpn(#[from] WebVpnError),
}

#[cfg(test)]
mod tests {
    use super::{Assignment, AssignmentStatus};

    #[test]
    fn parses_the_three_standard_statuses() {
        use AssignmentStatus::{Completed, PendingReview, Unsubmitted};
        for (text, expected) in [
            ("未提交", Unsubmitted),
            ("待批阅", PendingReview),
            ("已完成", Completed),
        ] {
            assert_eq!(AssignmentStatus::from_display_name(text), expected);
        }
    }

    #[test]
    fn preserves_custom_status_labels_and_peer_review_completion() {
        for (text, expected_completed) in [("已互评", true), ("待互评", false), ("其他状态", false)]
        {
            let status = AssignmentStatus::from_display_name(&format!(" {text} "));
            assert_eq!(
                status,
                AssignmentStatus::Custom {
                    name: text.to_owned()
                }
            );
            assert_eq!(status.display_name(), text);
            let json = serde_json::to_string(&status).unwrap();
            assert_eq!(
                serde_json::from_str::<AssignmentStatus>(&json).unwrap(),
                status
            );

            let assignment = Assignment {
                title: "测试作业".to_owned(),
                course_name: "测试课程".to_owned(),
                status,
                deadline: None,
                icon_url: "https://example.org/icon.png".parse().unwrap(),
                detail_url: "https://example.org/work".parse().unwrap(),
            };
            assert_eq!(assignment.is_completed(), expected_completed);
        }
    }
}
