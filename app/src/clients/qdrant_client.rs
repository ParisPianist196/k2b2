use qdrant_client::qdrant::{CreateCollectionBuilder, Distance, VectorParamsBuilder};
use qdrant_client::qdrant::{PointStruct, UpsertPointsBuilder};
use qdrant_client::{Qdrant, QdrantError};

pub const COLLECTION: &str = "ravelry_collection";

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
