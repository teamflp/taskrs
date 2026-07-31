//! API web de `taskrs`, construite avec Axum et persistée avec sqlx/SQLite.
//!
//! Voir le livre *Apprendre à programmer en Rust*, chapitres « Créer une API
//! avec Axum » et « Persistance des données avec sqlx ».

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::SqlitePool;
use taskrs_core::{Tache, TacheError};
use thiserror::Error;

#[derive(Debug, Deserialize)]
struct NouvelleTacheDto {
    titre: String,
    #[serde(default = "priorite_par_defaut")]
    priorite: u8,
}

fn priorite_par_defaut() -> u8 {
    3
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
struct TacheDto {
    id: i64,
    titre: String,
    priorite: i64,
    terminee: bool,
}

#[derive(Clone)]
struct EtatApplication {
    pool: SqlitePool,
}

/// Regroupe, sous un seul type, toutes les erreurs qu'un *handler* peut
/// renvoyer : la validation métier de `taskrs-core` (mauvaise requête), une
/// tâche introuvable, ou un échec de la base de données.
#[derive(Debug, Error)]
enum ErreurApi {
    #[error(transparent)]
    Validation(#[from] TacheError),
    #[error("tâche introuvable")]
    Introuvable,
    #[error("erreur de base de données : {0}")]
    Bdd(#[from] sqlx::Error),
}

impl IntoResponse for ErreurApi {
    fn into_response(self) -> Response {
        match self {
            ErreurApi::Validation(erreur) => {
                (StatusCode::BAD_REQUEST, erreur.to_string()).into_response()
            }
            ErreurApi::Introuvable => {
                (StatusCode::NOT_FOUND, "Tâche introuvable").into_response()
            }
            ErreurApi::Bdd(erreur) => {
                (StatusCode::INTERNAL_SERVER_ERROR, erreur.to_string()).into_response()
            }
        }
    }
}

async fn creer_table_si_absente(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS taches (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            titre TEXT NOT NULL,
            priorite INTEGER NOT NULL DEFAULT 3,
            terminee BOOLEAN NOT NULL DEFAULT 0
        )",
    )
    .execute(pool)
    .await?;
    Ok(())
}

async fn lister_taches(
    State(etat): State<EtatApplication>,
) -> Result<Json<Vec<TacheDto>>, ErreurApi> {
    let taches = sqlx::query_as::<_, TacheDto>(
        "SELECT id, titre, priorite, terminee FROM taches ORDER BY id",
    )
    .fetch_all(&etat.pool)
    .await?;
    Ok(Json(taches))
}

async fn creer_tache(
    State(etat): State<EtatApplication>,
    Json(payload): Json<NouvelleTacheDto>,
) -> Result<Json<i64>, ErreurApi> {
    // On réutilise ici les mêmes règles de validation que taskrs-core
    // (titre non vide, priorité entre 1 et 5), pour ne pas les dupliquer.
    Tache::valider(&payload.titre, payload.priorite)?;

    let resultat = sqlx::query("INSERT INTO taches (titre, priorite, terminee) VALUES (?, ?, 0)")
        .bind(payload.titre.trim())
        .bind(payload.priorite as i64)
        .execute(&etat.pool)
        .await?;

    Ok(Json(resultat.last_insert_rowid()))
}

async fn obtenir_tache(
    State(etat): State<EtatApplication>,
    Path(id): Path<i64>,
) -> Result<Json<TacheDto>, ErreurApi> {
    sqlx::query_as::<_, TacheDto>("SELECT id, titre, priorite, terminee FROM taches WHERE id = ?")
        .bind(id)
        .fetch_optional(&etat.pool)
        .await?
        .map(Json)
        .ok_or(ErreurApi::Introuvable)
}

async fn terminer_tache(
    State(etat): State<EtatApplication>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ErreurApi> {
    let resultat = sqlx::query("UPDATE taches SET terminee = 1 WHERE id = ?")
        .bind(id)
        .execute(&etat.pool)
        .await?;

    if resultat.rows_affected() > 0 {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ErreurApi::Introuvable)
    }
}

fn construire_routeur(etat: EtatApplication) -> Router {
    Router::new()
        .route("/taches", get(lister_taches).post(creer_tache))
        .route("/taches/{id}", get(obtenir_tache))
        .route("/taches/{id}/terminer", post(terminer_tache))
        .with_state(etat)
}

#[tokio::main]
async fn main() {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite://taskrs.db?mode=rwc")
        .await
        .expect("connexion à la base de données impossible");

    creer_table_si_absente(&pool)
        .await
        .expect("création de la table impossible");

    let app = construire_routeur(EtatApplication { pool });

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("taskrs API démarrée sur http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn app_de_test() -> Router {
        let pool = SqlitePoolOptions::new()
            .connect("sqlite::memory:")
            .await
            .unwrap();
        creer_table_si_absente(&pool).await.unwrap();
        construire_routeur(EtatApplication { pool })
    }

    #[tokio::test]
    async fn creer_puis_lister_une_tache() {
        let app = app_de_test().await;

        let reponse = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/taches")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"titre":"Tester l'API","priorite":4}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(reponse.status(), StatusCode::OK);

        let reponse = app
            .oneshot(
                Request::builder()
                    .uri("/taches")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(reponse.status(), StatusCode::OK);

        let corps = reponse.into_body().collect().await.unwrap().to_bytes();
        let taches: Vec<TacheDto> = serde_json::from_slice(&corps).unwrap();
        assert_eq!(taches.len(), 1);
        assert_eq!(taches[0].titre, "Tester l'API");
    }

    #[tokio::test]
    async fn creer_avec_un_titre_vide_renvoie_400() {
        let app = app_de_test().await;

        let reponse = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/taches")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"titre":"   ","priorite":3}"#))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(reponse.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn obtenir_une_tache_inexistante_renvoie_404() {
        let app = app_de_test().await;

        let reponse = app
            .oneshot(
                Request::builder()
                    .uri("/taches/999")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(reponse.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn terminer_une_tache_existante_renvoie_204() {
        let app = app_de_test().await;

        let reponse = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/taches")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"titre":"Une tâche","priorite":2}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        let corps = reponse.into_body().collect().await.unwrap().to_bytes();
        let id: i64 = serde_json::from_slice(&corps).unwrap();

        let reponse = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/taches/{}/terminer", id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(reponse.status(), StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn terminer_une_tache_inexistante_renvoie_404() {
        let app = app_de_test().await;

        let reponse = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/taches/999/terminer")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(reponse.status(), StatusCode::NOT_FOUND);
    }
}
