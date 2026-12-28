// @generated automatically by Diesel CLI.
// This file is regenerated automatically when you run `diesel migration run`.
// Do not edit manually - changes will be overwritten.

diesel::table! {
    authorities (name) {
        name -> Text,
    }
}

diesel::table! {
    users (id) {
        id -> Integer,
        login -> Text,
        password_hash -> Text,
        first_name -> Nullable<Text>,
        last_name -> Nullable<Text>,
        email -> Text,
        activated -> Bool,
        lang_key -> Nullable<Text>,
        image_url -> Nullable<Text>,
        created_by -> Nullable<Text>,
        created_date -> Nullable<Timestamp>,
        last_modified_by -> Nullable<Text>,
        last_modified_date -> Nullable<Timestamp>,
    }
}

diesel::table! {
    user_authorities (user_id, authority_name) {
        user_id -> Integer,
        authority_name -> Text,
    }
}

diesel::joinable!(user_authorities -> users (user_id));
diesel::joinable!(user_authorities -> authorities (authority_name));

// Track 1-c.2 fix (2026-05-11): injection point for JDL-declared entity tables.
// POST_WRITING_ENTITIES iterates entities and calls source.addEntityToRustSchema
// for each, which injects a `diesel::table!` block here. Without these
// injections every handler/service `use crate::db::schema::<entity>` fails
// with E0432/E0433.
// jhipster-needle-add-entity-schema

diesel::allow_tables_to_appear_in_same_query!(
    authorities,
    users,
    user_authorities,
    // jhipster-needle-add-allow-table
);
