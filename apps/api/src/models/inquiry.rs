use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InquiryRecord {
    pub id: String,
    pub site_id: String,
    pub site_name: String,
    pub site_slug: Option<String>,
    #[serde(rename = "type")]
    pub inquiry_type: String,
    pub buyer_name: String,
    pub buyer_contact: String,
    pub company_name: String,
    pub country: String,
    pub summary: String,
    pub total_amount: i64,
    pub details: Value,
    pub status: String,
    pub created_at: String,
}
