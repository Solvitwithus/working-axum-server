// // src/notes/entity.rs

// use sea_orm::entity::prelude::*;
// use chrono::{DateTime, Utc};

// #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
// #[sea_orm(table_name = "notes")]
// pub struct Model {
//     #[sea_orm(primary_key)]
//     pub id: i32,
//     pub title: String,
//     pub content: Option<String>,
//     pub created_at: DateTime<Utc>,
// }

// #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
// pub enum Relation {}

// impl ActiveModelBehavior for ActiveModel {}



// src/notes/entity.rs

use sea_orm::entity::prelude::*;
use chrono::{DateTime, Utc};
use serde::Serialize; // <-- Add this

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize)] // <-- Add Serialize
#[sea_orm(table_name = "notes")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub title: String,
    pub content: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
