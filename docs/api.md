# Public registry API · v1

Read-only JSON; no authentication. Canonical technical terms, with recreational
names only in taxonomy presentation metadata. Model IDs are the SHA-256 hex digest
of the exact Hugging Face repository identifier. Repository renames currently
create a new identity; alias migration is not implemented.

| Endpoint | Response |
| --- | --- |
| `GET /api/v1/models` | `{version,total,page,page_size,data}` |
| `GET /api/v1/search?q=Qwen` | Same contract and filters as models |
| `GET /api/v1/models/{id}` | Model, sourced facts, classification claims, relationships |
| `GET /api/v1/models/{id}/relationships` | Direct source edges, including external parents |
| `GET /api/v1/breeders` | Namespace IDs and local model counts; unverified descriptions null |
| `GET /api/v1/taxonomy` | Technical IDs, meanings and optional display metadata |

List filters: `q`, `class`, `breeder`, `architecture`, `license`, `format`,
`max_params` (billions), `min_context` (tokens), `sort`, `page`.
Sort: `name`, `parameters`, `downloads`, `updated`. Page size is 9, page numbers
start at 1. Filters are intersected. Unknown numeric values are excluded from
numeric filters. Empty results return HTTP 200. Invalid filters return 400;
unknown IDs return 404. Unknown facts are absent from `facts`; consumers must not
interpret absence as zero or false. The human UI displays these as Unknown.

```sh
curl 'http://localhost:3067/api/v1/models?class=distilled&max_params=2'
```

Relations point child → source. `distilled_from` denotes knowledge transfer;
`fine_tuned_from` denotes weight ancestry. An untyped base declaration is
`base_model_unspecified`. No inferred relationships from names. A teacher's
`teacher_of` relationship is the inverse of the stored `distilled_from` edge.

Ancestor/descendant traversal, general pagination for breeders, benchmark filters,
revision history, and an OpenAPI specification are planned for Phase 2. They are
not silently exposed as working endpoints. API consumers should tolerate added
fields; this early v1 schema is not yet a long-term compatibility guarantee.
