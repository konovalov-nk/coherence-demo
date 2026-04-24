This is rough ERD diagram in mermaid.
What we already identified is that 
Assertions should link to evidence artifacts, because we want to display them to user,
so they can do diff between old / new state when running E2E test (PLAN).

E.g. for SPEC we might want to store DataDog alerts/thresholds, queries, whatever.
But it doesn't make sense to do this for CLI tool that only works locally.

Later we'll refine what needs to be normalized, and any extra tables / fields.
If there's something we cannot do because of missing field, link, foreign key, feel free to add.

erDiagram
    SPEC {
        string id PK
        string slug UK
        string title
        string description
        string level
        string status
        datetime created_at
        datetime updated_at
    }

    SPEC_RELATION {
        string id PK
        string parent_spec_id FK
        string child_spec_id FK
        string relation_kind
    }

    ACCEPTANCE_CRITERION {
        string id PK
        string spec_id FK
        string title
        string intent
        string review_mode
        string risk_level
        datetime created_at
    }

    ACCEPTANCE_CRITERION_CONCERN {
        string id PK
        string slug UK
        string name
        string description
    }

    ACCEPTANCE_CRITERION_CONCERN_LINK {
        string id PK
        string ac_id FK
        string concern_id FK
    }

    PLAN {
        string id PK
        string ac_id FK
        string plan_kind
        string runtime_kind
        string setup_profile
        string status
        datetime created_at
    }

    PLAN_STEP {
        string id PK
        string plan_id FK
        int step_index
        string op
        string description
    }

    ASSERTION {
        string id PK
        string plan_id FK
        string kind
        string description
    }

    RUN {
        string id PK
        string plan_id FK
        string spec_version
        string commit_sha
        string runtime_version
        string fixture_version
        string result
        datetime started_at
        datetime finished_at
    }

    ASSERTION_RESULT {
        string id PK
        string run_id FK
        string assertion_id FK
        string status
        string note
    }

    EVIDENCE_BUNDLE {
        string id PK
        string run_id FK
        datetime created_at
    }

    EVIDENCE_ARTIFACT {
        string id PK
        string bundle_id FK
        string kind
        string path
        string description
    }

    ASSERTION_EVIDENCE_LINK {
        string id PK
        string assertion_result_id FK
        string artifact_id FK
    }

    REVIEW_DECISION {
        string id PK
        string run_id FK
        string status
        string note
        datetime decided_at
    }

    COMMIT_LINK {
        string id PK
        string commit_sha
        string ac_id FK
    }

    CODE_INDEX_VERSION {
        string id PK
        string repo
        string commit_sha
        string language
        string indexer
        string indexer_version
        string content_hash
        datetime created_at
    }

    CODE_ARTIFACT {
        string id PK
        string index_version_id FK
        string artifact_kind
        string file_path
        string symbol
        string language
        string display_name
    }

    CODE_OCCURRENCE {
        string id PK
        string code_artifact_id FK
        string file_path
        string symbol_role
        int start_line
        int start_col
        int end_line
        int end_col
    }

    AC_CODE_LINK {
        string id PK
        string ac_id FK
        string code_artifact_id FK
        string reason
        string link_kind
    }

    CROSS_LANG_EDGE {
        string id PK
        string src_artifact_id FK
        string dst_artifact_id FK
        string kind
        string evidence
        float confidence
    }

    SPEC ||--|{ ACCEPTANCE_CRITERION : contains
    SPEC ||--o{ SPEC_RELATION : parent_of
    SPEC ||--o{ SPEC_RELATION : child_of

    ACCEPTANCE_CRITERION ||--o{ ACCEPTANCE_CRITERION_CONCERN_LINK : tagged_with
    ACCEPTANCE_CRITERION_CONCERN ||--o{ ACCEPTANCE_CRITERION_CONCERN_LINK : classifies

    ACCEPTANCE_CRITERION ||--o{ PLAN : validated_by
    PLAN ||--|{ PLAN_STEP : executes
    PLAN ||--o{ ASSERTION : checks
    PLAN ||--o{ RUN : produces

    RUN ||--|| EVIDENCE_BUNDLE : emits
    EVIDENCE_BUNDLE ||--|{ EVIDENCE_ARTIFACT : contains

    RUN ||--o{ ASSERTION_RESULT : evaluates
    ASSERTION ||--o{ ASSERTION_RESULT : recorded_as
    ASSERTION_RESULT ||--o{ ASSERTION_EVIDENCE_LINK : supported_by
    EVIDENCE_ARTIFACT ||--o{ ASSERTION_EVIDENCE_LINK : proves

    RUN ||--o| REVIEW_DECISION : reviewed_as

    SPEC ||--o{ COMMIT_LINK : referenced_by
    ACCEPTANCE_CRITERION ||--o{ COMMIT_LINK : referenced_by

    CODE_INDEX_VERSION ||--o{ CODE_ARTIFACT : contains
    CODE_ARTIFACT ||--o{ CODE_OCCURRENCE : appears_as
    ACCEPTANCE_CRITERION ||--o{ AC_CODE_LINK : linked_to
    CODE_ARTIFACT ||--o{ AC_CODE_LINK : linked_from
    CODE_ARTIFACT ||--o{ CROSS_LANG_EDGE : source_of
    CODE_ARTIFACT ||--o{ CROSS_LANG_EDGE : target_of
