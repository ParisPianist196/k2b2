use std::{env, sync::Arc};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use qdrant_client::{
    Qdrant,
    qdrant::{
        Condition, Filter, GetPointsBuilder, PointStruct, QueryPointsBuilder, UpsertPointsBuilder,
        value::Kind, vector_output::Vector, vectors::VectorsOptions,
    },
};
use serde::{Deserialize, Serialize};

use crate::{
    clients::ravelry_client::{self, RavelryClient},
    helpers::{
        qdrant_helpers::{COLLECTION, N_RETRIEVE},
        util::e_status_fn,
    },
    structs::{
        errors::RoutesError,
        pattern::{ApiPatternData, ApiPatternItemWrapper},
    },
};

pub struct RoutesClient {
    pub addr: String,
    pub app: Router,
}

struct AppState {
    qdrant_client: Qdrant,
    ravelry_client: RavelryClient,
}

impl RoutesClient {
    pub async fn build() -> Result<RoutesClient, RoutesError> {
        let qdrant_client = Qdrant::from_url("http://localhost:6334").build()?;
        let ravelry_client = RavelryClient::build().await?;

        let shared_state = Arc::new(AppState {
            qdrant_client,
            ravelry_client,
        });
        let app = Router::new()
            .route("/", get(root))
            .route("/recommendations/{permalink}", get(recommendations))
            .with_state(shared_state);
        Ok(RoutesClient {
            app,
            addr: format!("0.0.0.0:{}", env::var("SERVER_PORT")?),
        })
    }
}

// basic handler that responds with a static string
pub async fn root() -> &'static str {
    "Hello, k2b2 fan!"
}

async fn recommendations(
    Path(permalink): Path<String>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<ApiPatternData>>, StatusCode> {
    dbg!(&permalink);
    let search_result = state
        .qdrant_client
        .query(
            QueryPointsBuilder::new(COLLECTION)
                .filter(Filter::must([Condition::matches(
                    "permalink",
                    permalink.clone(),
                )]))
                .with_payload(true)
                .with_vectors(true),
        )
        .await
        .map_err(e_status_fn)?;

    let mut items: Vec<ApiPatternData> = vec![];
    let point_vec: Vec<f32>;

    dbg!(&search_result);
    if search_result.result.is_empty() {
        dbg!("Not found, fetching from ravelry and upserting");
        let pattern_wrapper = &state
            .ravelry_client
            .search_for_pattern_by_permalink(permalink)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        let pattern: &ApiPatternData = &state
            .ravelry_client
            .get_pattern(pattern_wrapper.patterns[0].id)
            .await
            .map_err(e_status_fn)?
            .pattern;
        let point = pattern.to_qdrant_point().map_err(e_status_fn)?;

        // vectorize and upsert
        let response = state
            .qdrant_client
            .upsert_points(UpsertPointsBuilder::new(COLLECTION, vec![point]).wait(true))
            .await
            .map_err(e_status_fn)?;

        dbg!(response);

        point_vec = pattern.get_vec().map_err(e_status_fn)?
    } else {
        dbg!(" found, getting from qdrant");

        let id = search_result.result[0].get("id").as_str().unwrap();

        let point = &state
            .qdrant_client
            .get_points(
                GetPointsBuilder::new(
                    COLLECTION,
                    vec![id.parse::<u64>().map_err(e_status_fn)?.into()],
                )
                .with_vectors(true),
            )
            .await
            .map_err(e_status_fn)?
            .result[0];

        point_vec = match &point.vectors.as_ref().unwrap().get_vector().unwrap() {
            Vector::Dense(v) => v.data.clone(),
            _ => return Err(StatusCode::BAD_REQUEST.into()),
        };
    }

    let search_result = &state
        .qdrant_client
        .query(
            QueryPointsBuilder::new(COLLECTION)
                .query(point_vec)
                .limit(N_RETRIEVE)
                .with_payload(true),
        )
        .await
        .map_err(e_status_fn)?;

    for res in &search_result.result {
        let mut pattern_data = ApiPatternData::default();
        pattern_data.id = res
            .get("id")
            .as_str()
            .unwrap()
            .parse::<u64>()
            .map_err(e_status_fn)?;
        pattern_data.name = res.get("name").as_str().unwrap().to_string();
        pattern_data.permalink = res.get("permalink").as_str().unwrap().to_string();

        items.push(pattern_data);
    }
    Ok(Json(items))
}
