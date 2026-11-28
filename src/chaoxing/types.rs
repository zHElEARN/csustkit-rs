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
    PendingPeerReview,
    PeerReviewed,
    Custom { name: String },
}

impl AssignmentStatus {
    pub const fn display_name(&self) -> &str {
        match self {
            Self::Unsubmitted => "未提交",
            Self::PendingReview => "待批阅",
            Self::Completed => "已完成",
            Self::PendingPeerReview => "待互评",
            Self::PeerReviewed => "已互评",
            Self::Custom { name } => name.as_str(),
        }
    }

    pub(super) fn from_display_name(name: &str) -> Self {
        match name {
            "未提交" => Self::Unsubmitted,
            "待批阅" => Self::PendingReview,
            "已完成" => Self::Completed,
            "待互评" => Self::PendingPeerReview,
            "已互评" => Self::PeerReviewed,
            _ => Self::Custom {
                name: name.to_owned(),
            },
        }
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

#[cfg_attr(feature = "uniffi", uniffi::export(name = "ChaoxingAssignment"))]
impl Assignment {
    /// 是否有截止时间且需要学生操作。
    pub const fn needs_action(&self) -> bool {
        self.deadline.is_some()
            && matches!(
                self.status,
                AssignmentStatus::Unsubmitted | AssignmentStatus::PendingPeerReview
            )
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
