# Knitty Knitty Bang Bang (K2B2)

## Design Notes

### Extract
- Batch job that runs once a week. Since the ids seem incremental, I'll only get ids larger than the last id I have. 
- Get 100 pages of 100 per job 
- Store vectors in Qdrant