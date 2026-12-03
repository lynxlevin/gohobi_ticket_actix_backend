use domain_services::diary_tag::DiaryTagWithDiaryCount;
use entities::diaries_diarytag::{self, Model};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Debug, Serialize, PartialEq)]
pub struct GetDiaryTagResponse {
    pub id: Uuid,
    pub text: String,
    pub sort_no: i32,
    pub diary_count: i64,
}
impl From<DiaryTagWithDiaryCount> for GetDiaryTagResponse {
    fn from(value: DiaryTagWithDiaryCount) -> Self {
        Self { id: value.id, text: value.text, sort_no: value.sort_no, diary_count: value.diary_count }
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct ListDiaryTagsResponse {
    pub diary_tags: Vec<ListDiaryTagItem>,
}
#[derive(Deserialize, Debug, Serialize, PartialEq)]
pub struct ListDiaryTagItem {
    pub id: Uuid,
    pub text: String,
    pub sort_no: i32,
}
impl From<Model> for ListDiaryTagItem {
    fn from(value: Model) -> Self {
        Self { id: value.id, text: value.text, sort_no: value.sort_no }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct BulkUpdateDiaryTagResponse {
    pub diary_tags: Vec<BulkUpdateDiaryTagItem>,
}
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct BulkUpdateDiaryTagItem {
    pub id: Uuid,
    pub text: String,
    pub sort_no: i32,
}
impl From<diaries_diarytag::Model> for BulkUpdateDiaryTagItem {
    fn from(value: diaries_diarytag::Model) -> Self {
        Self { id: value.id, text: value.text, sort_no: value.sort_no }
    }
}
