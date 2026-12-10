use crate::models::*;
use axum::{response::IntoResponse, Json};

// ---- CRUD for Questions ----

pub async fn create_question(Json(question): Json<Question>) -> impl IntoResponse {
    Json(QuestionDetail {
        question_uuid: "question_uuid".to_string(),
        title: question.title,
        description: question.description,
        created_at: "created_at".to_string(),
    })
}

pub async fn read_questions() -> impl IntoResponse {
    Json(vec![QuestionDetail {
        question_uuid: "question_uuid".to_string(),
        title: "title".to_string(),
        description: "description".to_string(),
        created_at: "created_at".to_string(),
    }])
}

pub async fn delete_question(Json(question_uuid): Json<QuestionId>) {
    // no default implementation needed
}

// ---- CRUD for Answers ----

pub async fn create_answer(Json(answer): Json<Answer>) -> impl IntoResponse {
    Json(AnswerDetail {
        answer_uuid: "answer_uuid".to_string(),
        question_uuid: answer.question_uuid,
        content: answer.content,
        created_at: "created_at".to_string(),
    })
}

pub async fn read_answers(Json(question_id): Json<QuestionId>) -> impl IntoResponse {
    Json(vec![AnswerDetail {
        answer_uuid: "answer_uuid".to_string(),
        question_uuid: question_id.question_uuid,
        content: "content".to_string(),
        created_at: "created_at".to_string(),
    }])
}

pub async fn delete_answer(Json(answer_id): Json<AnswerId>) {
    // no default implementation needed
}
