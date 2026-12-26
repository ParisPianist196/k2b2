use qdrant_client::qdrant::point_id::PointIdOptions;
use qdrant_client::qdrant::{
    CreateCollectionBuilder, Distance, QueryPointsBuilder, VectorParamsBuilder,
};
use qdrant_client::qdrant::{PointStruct, UpsertPointsBuilder};
use qdrant_client::{Qdrant, QdrantError};

use crate::helpers::pattern_helpers::get_patterns_from_final;
use crate::helpers::util::e_fn;
use crate::structs::pattern::{ApiPatternData, VECTOR_SIZE};

pub const COLLECTION: &str = "ravelry_collection";
pub const N_RETRIEVE: u64 = 10;

pub async fn test() -> Result<(), QdrantError> {
    // The Rust client uses Qdrant's gRPC interface
    let client = Qdrant::from_url("http://localhost:6334").build()?;

    client
        .create_collection(
            CreateCollectionBuilder::new("test_collection")
                .vectors_config(VectorParamsBuilder::new(4, Distance::Dot)),
        )
        .await?;

    let points = vec![
        PointStruct::new(1, vec![0.05, 0.61, 0.76, 0.74], [("city", "Berlin".into())]),
        PointStruct::new(2, vec![0.19, 0.81, 0.75, 0.11], [("city", "London".into())]),
        PointStruct::new(3, vec![0.36, 0.55, 0.47, 0.94], [("city", "Moscow".into())]),
        // ..truncated
    ];

    let response = client
        .upsert_points(UpsertPointsBuilder::new("test_collection", points).wait(true))
        .await?;

    dbg!(response);
    use qdrant_client::qdrant::QueryPointsBuilder;

    let search_result = client
        .query(
            QueryPointsBuilder::new("test_collection")
                .query(vec![0.2, 0.1, 0.9, 0.7])
                .limit(3),
        )
        .await?;

    dbg!(search_result);

    Ok(())
}

pub fn make_client() -> Result<Qdrant, String> {
    let client = Qdrant::from_url("http://localhost:6334")
        .build()
        .map_err(e_fn)?;
    Ok(client)
}

pub async fn recreate_collection(client: &Qdrant) -> Result<(), String> {
    client.delete_collection(COLLECTION).await.unwrap();
    client
        .create_collection(
            CreateCollectionBuilder::new(COLLECTION)
                .vectors_config(VectorParamsBuilder::new(VECTOR_SIZE as u64, Distance::Dot)),
        )
        .await
        .map_err(e_fn)?;
    Ok(())
}

pub async fn upsert_items(client: &Qdrant, points: Vec<PointStruct>) -> Result<(), String> {
    let response = client
        .upsert_points(UpsertPointsBuilder::new(COLLECTION, points).wait(true))
        .await
        .map_err(e_fn);
    dbg!(response).unwrap();
    Ok(())
}

pub async fn query_collection(client: Qdrant, items: Vec<ApiPatternData>) -> Result<(), String> {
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
        QUERY_IDX, items[QUERY_IDX].name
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
        let found = items.iter().find(|i| i.id as u64 == *id);
        println!("{:?}", found.unwrap().name)
    }
    Ok(())
}

pub async fn reupload_points() -> Result<(), String> {
    let client = make_client()?;
    recreate_collection(&client).await?;
    let items = get_patterns_from_final();
    let points: Vec<PointStruct> = items
        .iter()
        .map(|i| i.to_qdrant_point())
        .collect::<Result<Vec<_>, _>>()
        .map_err(e_fn)?;
    upsert_items(&client, points).await?;
    Ok(())
}
