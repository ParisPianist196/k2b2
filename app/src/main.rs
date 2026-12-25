pub mod clients;
pub mod helpers;
pub mod structs;
use crate::{
    clients::qdrant_client::{COLLECTION, test},
    structs::pattern::{PatternItem, VECTOR_SIZE},
};
use std::fs;

use qdrant_client::{
    Qdrant,
    qdrant::{
        CreateCollectionBuilder, Distance, PointStruct, QueryPointsBuilder, UpsertPointsBuilder,
        VectorParamsBuilder,
    },
};
use tokio;

use crate::helpers::util::e_fn;

#[tokio::main]
async fn main() -> Result<(), String> {
    let client = Qdrant::from_url("http://localhost:6334")
        .build()
        .map_err(e_fn)?;

    // client.delete_collection("test_collection").await.unwrap();
    // client
    //     .delete_collection("ravelry_collection")
    //     .await
    //     .unwrap();
    // client
    //     .create_collection(
    //         CreateCollectionBuilder::new("ravelry_collection")
    //             .vectors_config(VectorParamsBuilder::new(VECTOR_SIZE as u64, Distance::Dot)),
    //     )
    //     .await
    //     .map_err(e_fn)?;

    let items: Vec<PatternItem> =
        serde_json::from_str(&fs::read_to_string("./src/data/final.json").unwrap()).unwrap();

    // let points: Vec<PointStruct> = items
    //     .iter()
    //     .map(|i| i.to_qdrant_point())
    //     .collect::<Result<Vec<_>, _>>()
    //     .map_err(e_fn)?;

    // let response = client
    //     .upsert_points(UpsertPointsBuilder::new("ravelry_collection", points).wait(true))
    //     .await
    //     .map_err(e_fn);

    // dbg!(response).unwrap();

    let search_result = client
        .query(
            QueryPointsBuilder::new(COLLECTION)
                .query(items[0].get_vec().map_err(e_fn)?)
                .limit(3),
        )
        .await
        .map_err(e_fn)?;

    dbg!(search_result);
    Ok(())
}
