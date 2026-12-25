pub mod clients;
pub mod helpers;
pub mod structs;
use crate::{
    clients::qdrant_client::COLLECTION,
    structs::pattern::{PatternItem, VECTOR_SIZE},
};
use std::fs;

use qdrant_client::{
    Qdrant,
    qdrant::{
        CreateCollectionBuilder, Distance, PointStruct, QueryPointsBuilder, UpsertPointsBuilder,
        VectorParamsBuilder, point_id::PointIdOptions,
    },
};
use tokio;

use crate::helpers::util::e_fn;

#[tokio::main]
async fn main() -> Result<(), String> {
    let client = Qdrant::from_url("http://localhost:6334")
        .build()
        .map_err(e_fn)?;

    // client
    //     .delete_collection(COLLECTION)
    //     .await
    //     .unwrap();
    // client
    //     .create_collection(
    //         CreateCollectionBuilder::new(COLLECTION)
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
    //     .upsert_points(UpsertPointsBuilder::new(COLLECTION, points).wait(true))
    //     .await
    //     .map_err(e_fn);

    // dbg!(response).unwrap();
    const QUERY_IDX: usize = 0;

    let search_result = client
        .query(
            QueryPointsBuilder::new(COLLECTION)
                .query(items[QUERY_IDX].get_vec().map_err(e_fn)?)
                .limit(3),
        )
        .await
        .map_err(e_fn)?;

    println!(
        "Querying index {:?} named {:?}",
        QUERY_IDX, items[QUERY_IDX].data.name
    );

    for res in search_result.result {
        let id = res
            .id
            .as_ref()
            .and_then(|id| id.point_id_options.as_ref())
            .and_then(|id| match id {
                PointIdOptions::Num(n) => Some(n),
                _ => None,
            })
            .unwrap();
        let found = items.iter().find(|i| i.data.id as u64 == *id);
        println!("{:?}", found.unwrap().data.name)
    }
    Ok(())
}
