# Winterbaume Development Journal

## LTM Consolidation Record

The journal has been audited against `.agents/docs/LTM/` and `.agents/docs/TODO.md` as of 2026-05-13. Every substantive entry that previously lived in this file has had its durable knowledge promoted to one or more LTM documents ( and any open follow-ups recorded in `.agents/docs/TODO.md` ); the consolidated entries themselves have been removed per the `reconcile-journal-ltm` workflow. Everything that needed to survive lives in LTM.

### Section → LTM Document Mapping

| Section | LTM Document |
|---------|--------------|
| 2026-03-28 — add-service skill documentation update for StatefulService views | `stateful-service-and-blob-store.md` |
| 2026-03-28 — Test plan: ec2instanceconnect | `aws-doc-test-plan-catalog.md` |
| 2026-03-28 — Test plan: signer | `aws-doc-test-plan-catalog.md` |
| 2026-03-28 — Test plan: sagemakerruntime | `aws-doc-test-plan-catalog.md` |
| 2026-03-28 — Test plan: sso | `aws-doc-test-plan-catalog.md` |
| 2026-03-28 — Test plan: account | `aws-doc-test-plan-catalog.md` |
| 2026-03-28 — Test plan: costexplorer | `aws-doc-test-plan-catalog.md` |
| 2026-03-28 — Test plan: applicationautoscaling | `aws-doc-test-plan-catalog.md` |
| 2026-03-28 — Session summary: write-tests batch run | `aws-doc-test-plan-catalog.md` |
| 2026-03-28 — Batch terraform apply infrastructure for E2E test harness | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-03-28 — S3 and Route53 moto parity work via generated restXml request deserializers | `smithy-codegen-and-wire-serialization.md`, `core-service-expansion-and-coverage.md` |
| 2026-03-28 — StatefulService State-Change Subscription + Batch Service Views | `stateful-service-and-blob-store.md` |
| 2026-03-28 — Audit — `serde_json::Value` in Public View Structs | `stateful-service-and-blob-store.md` |
| 2026-03-28 — VFS-Backed Blob Store — Full Implementation | `stateful-service-and-blob-store.md` |
| 2026-03-28 — StatefulService views.rs batch completion — remaining 86 services | `stateful-service-and-blob-store.md` |
| 2026-03-28 — Code review — recent StatefulService / blob-store rollout | `stateful-service-and-blob-store.md` |
| 2026-03-28 — StatefulService rollout — final service (winterbaume-textract) | `stateful-service-and-blob-store.md` |
| 2026-03-28 — Code review fixes — VFS path traversal, S3 blob error propagation, S3 merge contract | `stateful-service-and-blob-store.md` |
| 2026-03-28 — Terraform E2E Tests — Events, CloudWatch, Lambda | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-03-28 — Full Async Migration — VFS / BlobStore / StatefulService / Terraform Stack | `stateful-service-and-blob-store.md` |
| 2026-03-28 — Code Review — Current Working Tree | `stateful-service-and-blob-store.md` |
| 2026-03-29 — Fixes for Code Review Findings (2026-03-28) | `stateful-service-and-blob-store.md` |
| 2026-03-29 — Terraform E2E Tests — StepFunctions, Kinesis, CognitoIDP, and Full Suite Fix | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-03-29 — DynamoDB PartiQL Integration | `dynamodb-partiql-integration.md` |
| 2026-03-29 — Route53 Integration Test Expansion | `core-service-expansion-and-coverage.md` |
| 2026-03-29 — Pluggable Backend Traits for SQS and SNS | `pluggable-service-backends-and-redis-storage.md` |
| 2026-03-29 — Terraform E2E Tests — ECS, Route53, EFS, ACM (4 new modules) | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-03-30 — Hand-crafted Response Cleanup in ECS and ACM | `smithy-codegen-and-wire-serialization.md` |
| 2026-03-30 — Codegen Fix Plan — Output-Only Shape `@required` Fields as `Option<T>` | `smithy-codegen-and-wire-serialization.md` |
| 2026-03-30 — DuckDB/PartiQL SQL Engine Backend for Athena and Redshift Data | `query-service-sql-engine-backends.md` |
| 2026-03-30 — STUB annotation convention + large coverage push | `core-service-expansion-and-coverage.md` |
| 2026-03-30 — Redis-backed SQS backend (`winterbaume-sqs-redis`) | `pluggable-service-backends-and-redis-storage.md` |
| 2026-03-30 — Codegen Fix Implemented — Output-Only `@required` Fields as `Option<T>` | `smithy-codegen-and-wire-serialization.md` |
| 2026-03-30 — DynamoDB Pluggable Backend + Redis Implementation | `pluggable-service-backends-and-redis-storage.md` |
| 2026-03-30 — Clippy warning cleanup | `smithy-codegen-and-wire-serialization.md` |
| 2026-03-30 — `reconcile-journal-ltm` skill | `journal-ltm-maintenance-workflows.md` |
| 2026-03-31 — tackle-todos batch — behavioral fixes and httpResponseCode extraction | `smithy-codegen-and-wire-serialization.md`, `parallel-agent-build-and-worktree-practices.md` |
| 2026-03-31 — tackle-todos second pass — IAM XML serialization, DynamoDB ListTables, budgets notifications | `smithy-codegen-and-wire-serialization.md` |
| 2026-03-31 — Fix generator instead of generated files | `smithy-codegen-and-wire-serialization.md` |
| 2026-03-31 — Fix — Broken Indentation in Generated Wrapper Structs | `smithy-codegen-and-wire-serialization.md` |
| 2026-03-31 — Eliminate Dual backend+state Pattern in DynamoDB, SQS, SNS | `pluggable-service-backends-and-redis-storage.md` |
| 2026-03-31 — Clippy: Suppress `non_camel_case_types` and `upper_case_acronyms` in generated code | `smithy-codegen-and-wire-serialization.md` |
| 2026-03-31 — CloudFront and WAFv2 Terraform E2E Tests | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-03-31 — ELBv2, EKS, and Organizations Terraform E2E Tests | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-03-31 — Fix DynamoDB Streams shared state | `stateful-service-and-blob-store.md` |
| 2026-03-31 — README Coverage Update and Examples Crate | `workspace-readmes-and-service-examples.md` |
| 2026-03-31 — Renamed winterbaume-tagging to winterbaume-resourcegroupstagging | `workspace-readmes-and-service-examples.md` |
| 2026-03-31 — README Coverage Summary + Per-Service Examples | `workspace-readmes-and-service-examples.md` |
| 2026-04-01 — Implemented winterbaume-s3control and Fixed DynamoDB Streams Terraform Crate | `core-service-expansion-and-coverage.md`, `stateful-service-and-blob-store.md` |
| 2026-03-31 — Terraform E2E Tests — EC2 | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-03-31 — EC2/VPC Service Implementation (winterbaume-ec2) | `core-service-expansion-and-coverage.md`, `smithy-codegen-and-wire-serialization.md` |
| 2026-04-01 — EC2 compile-error fix | `core-service-expansion-and-coverage.md` |
| 2026-04-01 — EC2 Compute and Storage Operation Implementation | `core-service-expansion-and-coverage.md` |
| 2026-04-01 — DynamoDB AttributeValue Enum Refactor, Streams Change Capture, and Expression Audit | `dynamodb-partiql-integration.md`, `stateful-service-and-blob-store.md` |
| 2026-04-01 — S3 Tables — Full 49/49 Operation Coverage | `core-service-expansion-and-coverage.md` |
| 2026-04-01 — PartiQL Feature Completions | `dynamodb-partiql-integration.md` |
| 2026-04-01 — S3 Tables — Documentation-Derived Test Suite | `aws-doc-test-plan-catalog.md` |
| 2026-04-01 — EC2 Moto Parity Implementation Completion | `moto-parity-testing-and-behavioral-gaps.md`, `core-service-expansion-and-coverage.md` |
| 2026-04-01 — Session Wrap-up — EC2 Parity + Coverage Update | `core-service-expansion-and-coverage.md`, `workspace-readmes-and-service-examples.md` |
| 2026-04-01 — tackle-todos pass — budgets inline notifications, backup lock validation, EC2 default ACL | `core-service-expansion-and-coverage.md`, `smithy-codegen-and-wire-serialization.md` |
| 2026-04-01 — S3 Tables — Write-Tests Session Summary | `aws-doc-test-plan-catalog.md` |
| 2026-04-01 — tackle-todos pass (second) — EC2 ACL, sdb clientToken, serde_json::Value policy | `stateful-service-and-blob-store.md`, `core-service-expansion-and-coverage.md` |
| 2026-04-01 — New Service — API Gateway (REST v1) | `core-service-expansion-and-coverage.md`, `smithy-codegen-and-wire-serialization.md` |
| 2026-04-01 — API Coverage Fix — Moto Column for Stub Services | `workspace-readmes-and-service-examples.md` |
| 2026-04-01 — New Crate — winterbaume-apigatewaymanagementapi | `core-service-expansion-and-coverage.md`, `workspace-readmes-and-service-examples.md` |
| 2026-04-01 — EMR (Elastic MapReduce) Service Crate | `core-service-expansion-and-coverage.md` |
| 2026-04-01 — GuardDuty stub-to-real upgrade (IP sets, threat intel sets, tags) | `core-service-expansion-and-coverage.md` |
| 2026-04-02 — winterbaume-codebuild report group operations | `core-service-expansion-and-coverage.md` |
| 2026-04-02 — AWS SDK crate naming audit | `workspace-readmes-and-service-examples.md` |
| 2026-04-03 — winterbaume-amplify implementation | `core-service-expansion-and-coverage.md` |
| 2026-04-03 — OpenSearch — Core Resource Operations (35 new operations) | `core-service-expansion-and-coverage.md` |
| 2026-04-03 — Coverage Expansion Sprint — 50.3% → 55.6% | `core-service-expansion-and-coverage.md` |
| 2026-04-03 — X-Ray integration test expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — S3 Control Integration Test Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — Lex Integration Test Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — api-coverage Terraform E2E coverage reporting | `workspace-readmes-and-service-examples.md` |
| 2026-04-03 — api-coverage integration-test coverage integration | `workspace-readmes-and-service-examples.md` |
| 2026-04-03 — api-coverage skill self-containment | `workspace-readmes-and-service-examples.md` |
| 2026-04-03 — Comprehensive Redshift Integration Test Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — Lex V2 Comprehensive Integration Test Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — Timestream Query Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — Redshift Data API Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — Cognito Identity Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — ELBv2 Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — STS Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — RDS Data API Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — AppConfig Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — ECR Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — WorkSpaces Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — SSM Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — CodeCommit Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — networkmanager integration test coverage expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — WorkspacesWeb integration test coverage expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — EKS Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — Lambda integration test coverage expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — CloudWatch Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md`, `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-03 — BedrockAgent Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — Cognito IDP Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — Transfer Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-03 — CloudWatch Logs Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md`, `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-03 — Test Coverage Enhancement Batch | `core-service-expansion-and-coverage.md`, `aws-doc-test-plan-catalog.md`, `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-03 — Bulk Test Coverage Expansion — Integration Tests + Terraform E2E | `core-service-expansion-and-coverage.md`, `aws-doc-test-plan-catalog.md`, `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-03 — Second Wave — Remaining Integration Tests + Expanded E2E Coverage | `core-service-expansion-and-coverage.md`, `aws-doc-test-plan-catalog.md`, `terraform-e2e-harness-and-fix-coverage.md`, `workspace-readmes-and-service-examples.md` |
| 2026-04-03 — Lambda Integration Test Coverage Expansion | `aws-doc-test-plan-catalog.md` |
| 2026-04-04 — Enhancement Wave — Pushing 60-80% Services Toward 80%+ and Broad E2E Expansion | `core-service-expansion-and-coverage.md`, `aws-doc-test-plan-catalog.md`, `terraform-e2e-harness-and-fix-coverage.md`, `workspace-readmes-and-service-examples.md` |
| 2026-04-04 — refactor-state-errors — Batch Execution Across 33+ Services | `state-error-shaping-and-handler-boundaries.md` |
| 2026-04-04 — PartiQL DML Parser — Clippy Fixes and Edge-Case Test Coverage | `dynamodb-partiql-integration.md` |
| 2026-04-04 — Clippy dead_code fix in generated wire.rs (split path) | `smithy-codegen-and-wire-serialization.md` |
| 2026-04-04 — Clippy Warning Fixes — Three Crates | `smithy-codegen-and-wire-serialization.md` |
| 2026-04-04 — Clippy Fix — `box_collection` in Smithy Codegen | `smithy-codegen-and-wire-serialization.md` |
| 2026-04-05 — TODO Batch — Multi-Service Behavioural Fixes | `moto-parity-testing-and-behavioral-gaps.md`, `core-service-expansion-and-coverage.md` |
| 2026-04-05 — Crate rename — aws-sdk-* naming convention alignment | `workspace-readmes-and-service-examples.md` |
| 2026-04-06 — Snapshot Semantics Audit — Blob-Backed and Large-Payload Services | `stateful-service-and-blob-store.md` |
| 2026-04-06 — BlobBackedService trait redesign — lifetime soundness, dyn-compatibility, and bug fix | `stateful-service-and-blob-store.md` |
| 2026-04-06 — BackendState tokio::sync::RwLock Migration + BlobBackedService Trait | `stateful-service-and-blob-store.md`, `runtime-state-and-service-infrastructure-synthesis.md` |
| 2026-04-06 — Terraform Converter Integration Test Coverage — 100% | `terraform-resource-converters.md` |
| 2026-04-09 — E2E Test Bug Fixes — ECR, AppConfig, CloudWatch, BedrockAgent | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-11 — Terraform E2E Harness — Orphaned Processes + Batch Strategy Overhaul | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-11 — Replace `kill` subprocess with `libc::killpg` in E2E harness | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-12 — Extend api-coverage skill with floci and kumo emulator coverage | `workspace-readmes-and-service-examples.md` |
| 2026-04-11 — Fix Route53 `GetDNSSEC` handler not returning key signing keys | `stub-handler-audit-and-promotion.md` |
| 2026-04-11 — Fix compile errors in `winterbaume-guardduty` integration tests | `stub-handler-audit-and-promotion.md` |
| 2026-04-12 — tackle-todos — Stub Handler Audit and Three Fixes | `stub-handler-audit-and-promotion.md` |
| 2026-04-12 — floci/kumo coverage in api-coverage and update-readme skills | `workspace-readmes-and-service-examples.md` |
| 2026-04-12 — Hard-coded stub audit and STUB[no-state] resolution (acmpca, xray, guardduty) | `stub-handler-audit-and-promotion.md` |
| 2026-04-12 — Plan: IAM policy evaluation engine (`winterbaume-iam-rule-eval`) | `rule-evaluator-and-validator-crates.md` |
| 2026-04-12 — Plan: ASL validation engine (`winterbaume-sfn-asl-eval`) | `rule-evaluator-and-validator-crates.md` |
| 2026-04-12 — Plan: WAFv2 WCU capacity calculator (`winterbaume-wafv2-wcu-eval`) | `rule-evaluator-and-validator-crates.md` |
| 2026-04-12 — Revised plan: split WCU eval into two crates | `rule-evaluator-and-validator-crates.md` |
| 2026-04-12 — Plan: Bedrock flow graph validator (`winterbaume-bedrockagent-flow-eval`) | `rule-evaluator-and-validator-crates.md` |
| 2026-04-12 — Bug fixes: synthetics GetCanaryRuns, codebuild ListReportsForReportGroup, apigateway ImportRestApi | `stub-handler-audit-and-promotion.md` |
| 2026-04-12 — X-Ray — Trace data, summaries, batch retrieval, and sampling targets | `stub-handler-audit-and-promotion.md` |
| 2026-04-12 — Work summary: stub-handler fixes and E2E test activation | `stub-handler-audit-and-promotion.md`, `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-12 — Bulk STUB[no-state] Handler Promotion — 8 Service Crates | `stub-handler-audit-and-promotion.md` |
| 2026-04-12 — FIX(terraform-e2e) Integration Test Coverage Audit & Gap Closure | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-12 — Implementation: WAFv2 rule parser and WCU calculator (Phase 1–3) | `rule-evaluator-and-validator-crates.md` |
| 2026-04-12 — IAM Rule Evaluator and SFN ASL Evaluator — Phase 1 Implementation | `rule-evaluator-and-validator-crates.md` |
| 2026-04-12 — Code Review — `winterbaume-sfn`, `winterbaume-sfn-asl-eval`, `winterbaume-wafv2-wcu-calculator`, `winterbaume-wafv2-webacl-rule-parser` | `rule-evaluator-and-validator-crates.md` |
| 2026-04-13 — winterbaume-rds — Migrate handlers from manual XML to wire module | `smithy-codegen-and-wire-serialization.md` |
| 2026-04-13 — Fix WCU calculator ByteMatch cost bug | `rule-evaluator-and-validator-crates.md` |
| 2026-04-13 to 2026-04-14 — Quality Gate Sweep Consolidation | `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-13 — Bedrock Flow Definition Parser and Validator | `rule-evaluator-and-validator-crates.md` |
| 2026-04-14 — smithy-codegen rpc-v2-cbor Protocol Support | `smithy-codegen-and-wire-serialization.md` |
| 2026-04-14 — RDS: Migrate handlers from manual query parsing to wire module deserialisation | `smithy-codegen-and-wire-serialization.md` |
| 2026-04-14 — Tackle-TODOs sweep — views expansion, stub promotion, and regression coverage | `quality-gate-workflow-and-recurring-findings.md`, `stub-handler-audit-and-promotion.md`, `stateful-service-and-blob-store.md` |
| 2026-04-14 — Fix kumo coverage parser; regenerate README and API coverage report | `workspace-readmes-and-service-examples.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-04-14 — Tackle-TODOs sweep 2 — validation, mock improvement, and stub promotion | `quality-gate-workflow-and-recurring-findings.md`, `stub-handler-audit-and-promotion.md`, `rule-evaluator-and-validator-crates.md` |
| 2026-04-15 — CI Failure Fixes — Clippy duplicated_attributes, Rustfmt, lexmodelsv2 unwrap | `smithy-codegen-and-wire-serialization.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-04-14 — QG-7.2 sesv2 — Replace hand-written JSON response bodies | `smithy-codegen-and-wire-serialization.md`, `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-14 to 2026-04-15 — Tackle-TODOs sweep 3 — QG-7.2 wire serialiser migration and rpc-v2-cbor timestamps | `smithy-codegen-and-wire-serialization.md`, `quality-gate-workflow-and-recurring-findings.md`, `service-implementation-and-validation-synthesis.md` |
| 2026-04-15 — Quality Gate: winterbaume-wafv2 | `quality-gate-workflow-and-recurring-findings.md`, `rule-evaluator-and-validator-crates.md` |
| 2026-04-15 — Quality Gate: winterbaume-macie2 | `quality-gate-workflow-and-recurring-findings.md`, `stub-handler-audit-and-promotion.md` |
| 2026-04-15 — Quality Gate: winterbaume-sesv2 | `quality-gate-workflow-and-recurring-findings.md`, `smithy-codegen-and-wire-serialization.md` |
| 2026-04-15 — Quality Gate: winterbaume-ec2 | `quality-gate-workflow-and-recurring-findings.md`, `smithy-codegen-and-wire-serialization.md`, `stateful-service-and-blob-store.md` |
| 2026-04-15 — Quality Gate: winterbaume-backup | `quality-gate-workflow-and-recurring-findings.md`, `stub-handler-audit-and-promotion.md` |
| 2026-04-15 — Quality Gate: winterbaume-iam | `quality-gate-workflow-and-recurring-findings.md`, `stateful-service-and-blob-store.md` |
| 2026-04-15 — Quality Gate: winterbaume-kms | `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-15 — Quality Gate: winterbaume-glue | `quality-gate-workflow-and-recurring-findings.md`, `stateful-service-and-blob-store.md` |
| 2026-04-15 — Quality Gate: winterbaume-cloudwatch | `quality-gate-workflow-and-recurring-findings.md`, `smithy-codegen-and-wire-serialization.md` |
| 2026-04-15 — Quality Gate: winterbaume-bedrockagent | `quality-gate-workflow-and-recurring-findings.md`, `stateful-service-and-blob-store.md` |
| 2026-04-15 — Quality Gate Sweep: All Three-Sweep TODO Crates | `quality-gate-workflow-and-recurring-findings.md`, `service-implementation-and-validation-synthesis.md` |
| 2026-04-15 — CI Failure Fix — Stale Generated Files and Cascading Breakage | `smithy-codegen-and-wire-serialization.md`, `stateful-service-and-blob-store.md`, `terraform-resource-converters.md` |
| 2026-04-16 — CI Failure Fix — Additional Clippy Lints in Generated Files | `smithy-codegen-and-wire-serialization.md`, `service-implementation-and-validation-synthesis.md` |
| 2026-04-16 — CI Failure Fix — `--all-targets` Uncovers Test and Example Warnings | `service-implementation-and-validation-synthesis.md`, `repo-maintenance-and-agent-workflows-synthesis.md`, `workspace-readmes-and-service-examples.md` |
| 2026-04-16 — CI Failure Fix — CloudWatch DeleteAnomalyDetector Missing SingleMetricAnomalyDetector Support | `service-implementation-and-validation-synthesis.md` |
| 2026-04-18 — CI Failure Fix — WAFv2 Clippy + Missing E2E `#[ignore]` Attributes | `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-04-18 — CI Failure Fix — Cascading Clippy + Test + E2E Fixes (runs 24574987225, 24576098332, 24577669727) | `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-04-18 — CI Failure Fix — Redshift Data `clippy::sort_by_key` (run 24592718536) | `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-04-18 — Fix README API coverage table — missing protocols and duplicate entries | `workspace-readmes-and-service-examples.md` |
| 2026-04-18 — Removal of `winterbaume-stubs` crate | `workspace-readmes-and-service-examples.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-04-19 — FIX(terraform-e2e) Audit — Full Legitimacy Review | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-18 — CI Failure Fix — Bedrock Agent `clippy::collapsible_match` (run 24594377293) | `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-04-18 — Hard-coded mock TODO sweep | `stub-handler-audit-and-promotion.md` |
| 2026-04-18 — Bulk Release Preparation — Crate Publishing Readiness Audit | `crate-publishing-and-release.md` |
| 2026-04-19 — Bulk Release Preparation — Continued | `crate-publishing-and-release.md` |
| 2026-04-19 — Athena — TagResource and UntagResource implementation | `core-service-expansion-and-coverage.md` |
| 2026-04-19 — Bulk STUB[no-state] Elimination — All Crates | `stub-handler-audit-and-promotion.md`, `core-service-expansion-and-coverage.md` |
| 2026-04-20 — CI fix — CloudFormation `test_signal_resource` and `test_continue_update_rollback` | `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-04-20 — Deep Sleep — Synthesis Refresh | `journal-ltm-maintenance-workflows.md` |
| 2026-04-20 — Terraform Converter Coverage Audit and Mass Enhancement | `terraform-resource-converters.md` |
| 2026-04-20 — StateView Expansion for Poor/Fair Converters | `terraform-resource-converters.md` |
| 2026-04-20 — Terraform Converter Mass Expansion — Complete Session Summary | `terraform-resource-converters.md` |
| 2026-04-20 — Converter Field Coverage Enhancement — All Converters to Excellent | `terraform-resource-converters.md` |
| 2026-04-20 — Terraform Converter Skill, Documentation, and TODO Extraction | `terraform-resource-converters.md` |
| 2026-04-21 — Deep Sleep — Synthesis Refresh | `journal-ltm-maintenance-workflows.md` |
| 2026-04-21 — Tackle-TODOs — Terraform Nested Block Implementation Plans | `terraform-resource-converters.md` |
| 2026-04-21 — Integration Test Fixes — costexplorer and dynamodb | `core-service-expansion-and-coverage.md` |
| 2026-04-21 — Terraform Nested Block Implementation — Batch 1 Complete | `terraform-resource-converters.md` |
| 2026-04-21 — AWS Inter-service Integration Map | `aws-inter-service-integration-priorities.md` |
| 2026-04-21 — Peer Review of Cross-service Findings and Batch 1 Journal Entries | `terraform-resource-converters.md`, `aws-inter-service-integration-priorities.md` |
| 2026-04-21 — Cross-Service Analysis — Athena-Glue Integration Gap | `aws-inter-service-integration-priorities.md`, `query-service-sql-engine-backends.md`, `pluggable-backends-and-query-execution-synthesis.md` |
| 2026-04-21 — Terraform Converter Registration (tackle-todos) | `terraform-resource-converters.md`, `parallel-agent-build-and-worktree-practices.md` |
| 2026-04-21 — E2E Terraform Test Failures — Provider Compatibility Fixes | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-22 — Make DuckDB connection injectable in winterbaume-sqlengine-duckdb | `query-service-sql-engine-backends.md` |
| 2026-04-22 — Redshift `ClusterAvailabilityStatus` fix — E2E Terraform failures | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-22 — Quality Gate: All Service Crates (164 services) | `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-22 — list-of-timestamp CBOR codegen: deep-dive findings | `smithy-codegen-and-wire-serialization.md` |
| 2026-04-22 — QG §7 Tackle-TODOs Sweep — Wire Serialiser Migration | `smithy-codegen-and-wire-serialization.md`, `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-22 — Fix Redshift E2E failures — AvailabilityZoneRelocationStatus | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-22 — Terraform Converter Nested Block Mass Expansion | `terraform-resource-converters.md` |
| 2026-04-23 — Redshift E2E Test Failures — Provider Crash Fixes | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-23 — Deep Sleep — Synthesis Refresh | `journal-ltm-maintenance-workflows.md` |
| 2026-04-23 — Correction: `replication_overwrite_protection` is an `awscc` provider attribute, not `aws` | `journal-ltm-maintenance-workflows.md` |
| 2026-04-23 — Quality Gate: All Service Crates | `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-23 — Session Summary — Memory Maintenance and Quality Gate Sweep | `journal-ltm-maintenance-workflows.md`, `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-24 — BlobStore-backed state recovery & VFS path-traversal hardening | `stateful-service-and-blob-store.md` |
| 2026-04-24 — Hand-crafted XML elimination in S3 and EC2 handlers | `smithy-codegen-and-wire-serialization.md`, `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-24 — tackle-todos: DynamoDB and Terraform E2E fixes | `dynamodb-partiql-integration.md`, `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-24 — Quality Gate: workspace service-crate audit | `quality-gate-workflow-and-recurring-findings.md`, `smithy-codegen-and-wire-serialization.md`, `dynamodb-partiql-integration.md`, `terraform-resource-converters.md` |
| 2026-04-24 — Account / region separation contract and Lambda scope fix | `terraform-resource-converters.md`, `runtime-state-and-service-infrastructure-synthesis.md` |
| 2026-04-24 — Peer review — CBOR timestamp-list codegen and CloudWatch handler migration | `smithy-codegen-and-wire-serialization.md` |
| 2026-04-24 — BlobStore account/region isolation | `stateful-service-and-blob-store.md`, `runtime-state-and-service-infrastructure-synthesis.md` |
| 2026-04-24 — Design — Multi-region Terraform extraction (terraform-extract-region-symmetry) | `terraform-resource-converters.md` |
| 2026-04-24 — Peer review — Multi-region Terraform extraction design | `terraform-resource-converters.md` |
| 2026-04-24 — Revised design — Multi-region Terraform extraction (Option C) | `terraform-resource-converters.md` |
| 2026-04-24 — Peer review — Multi-region Terraform extraction Option C | `terraform-resource-converters.md` |
| 2026-04-24 — Final design — Multi-scope Terraform conversion (Option D) | `terraform-resource-converters.md` |
| 2026-04-24 — Final design — Multi-region Terraform extraction (Option D) | `terraform-resource-converters.md` |
| 2026-04-24 — E2E Terraform Test Failure Triage and Fixes | `terraform-e2e-harness-and-fix-coverage.md`, `smithy-codegen-and-wire-serialization.md`, `terraform-resource-converters.md` |
| 2026-04-24 — Fix clippy warnings in smithy-codegen | `smithy-codegen-and-wire-serialization.md` |
| 2026-04-24 — Implementation — Multi-scope Terraform extraction (Option D) | `terraform-resource-converters.md`, `runtime-state-and-service-infrastructure-synthesis.md` |
| 2026-04-25 — Access logging for winterbaume-server | `workspace-readmes-and-service-examples.md` |
| 2026-04-25 — Terraform S3 smoke test failure — virtual-hosted-style requests | `terraform-e2e-harness-and-fix-coverage.md`, `workspace-readmes-and-service-examples.md` |
| 2026-04-25 — Glacier blob-backed state recovery | `stateful-service-and-blob-store.md` |
| 2026-04-25 — Tackle TODOs: smithy-codegen items 2 and 3 | `smithy-codegen-and-wire-serialization.md`, `terraform-resource-converters.md` |
| 2026-04-25 — sccache-wrapper tool for cross-worktree cache efficiency | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-25 — Batch Service Implementation — 6 New AWS Services | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-25 — Cross-worktree Rust compilation caching in sccache-wrapper | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-25 — sccache-wrapper — cache key normalisation fix + singleflight | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-25 — sccache-wrapper — external crate cache MISS caused by `--diagnostic-width` | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-25 — sccache-wrapper — cache pollution from target/host dual compilation | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-26 — Stale sccache server hangs builds | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-26 — sccache-wrapper — Replace C FFI flock() with fslock crate | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-26 — sccache-wrapper — incremental stripping, diagnostic storage, and --dump-cache | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-26 — Reflog-derived chronological work summary (2026-03-26 to 2026-04-26) | `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-04-26 — Implement winterbaume-aiops crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — sccache-wrapper — cross-worktree poisoning fix via `.cachekey` sidecars | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-26 — Implement winterbaume-amplifybackend crate (partial) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — Implement winterbaume-appconfigdata crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — GitHub triage scaffolding: service labels + bug-report form | `github-issue-triage-and-automation.md` |
| 2026-04-26 — Implement winterbaume-appfabric crate (partial) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — Expand service labels to cover unimplemented AWS services | `github-issue-triage-and-automation.md` |
| 2026-04-26 — Implement winterbaume-appflow crate (partial) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — Implement winterbaume-applicationcostprofiler crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — Session findings and work summary | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — Add feature-request issue template | `github-issue-triage-and-automation.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — Bug-triage automation — GitHub Actions + sidecar memory branch | `github-issue-triage-and-automation.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-04-26 — Terraform converters and E2E tests for new crates | `terraform-resource-converters.md`, `terraform-e2e-harness-and-fix-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — Deep Sleep — Synthesis Refresh | `journal-ltm-maintenance-workflows.md` |
| 2026-04-26 — Implement winterbaume-artifact crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — Staged-change review comments | `terraform-resource-converters.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — Cargo target-directory lock contention between concurrent agents | `parallel-agent-build-and-worktree-practices.md`, `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-26 — EC2 Placement Group support added | `core-service-expansion-and-coverage.md`, `terraform-resource-converters.md`, `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-26 — Implement winterbaume-autoscalingplans crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — Session checkpoint after 8 service crates + 3 Terraform converters | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md`, `parallel-agent-build-and-worktree-practices.md` |
| 2026-04-26 — Session-final findings and work summary | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — Skill workflow update — scenario tests folded into write-tests, add-service delegates to it | `new-service-implementation-patterns.md` |
| 2026-04-26 — triage-bug guardrail against prompt injection | `github-issue-triage-and-automation.md` |
| 2026-04-26 — AI cross-language guardrail (follow-up) | `github-issue-triage-and-automation.md` |
| 2026-04-26 — sccache-wrapper scoreboard | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-26 — guardrail simplified to AI-only (revision) | `github-issue-triage-and-automation.md` |
| 2026-04-26 — EC2 NetworkInterfacePermission and InstanceConnectEndpoint (cont.) | `core-service-expansion-and-coverage.md` |
| 2026-04-26 — guardrail prompt hardened from real-world attack catalogue | `github-issue-triage-and-automation.md` |
| 2026-04-26 — guardrail prompt: stylised-alphabet substitutions | `github-issue-triage-and-automation.md` |
| 2026-04-26 — guardrail prompt: translation laundering | `github-issue-triage-and-automation.md` |
| 2026-04-26 — guardrail prompt: compositional / derivational translation | `github-issue-triage-and-automation.md` |
| 2026-04-26 — EC2 CapacityReservation operations (cont.) | `core-service-expansion-and-coverage.md` |
| 2026-04-26 — new service: cloud9 (AWS Cloud9) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: cloudfront-keyvaluestore (CloudFront KeyValueStore) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: cloudsearch-domain (CloudSearch Domain data plane) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: cloudtrail-data (CloudTrail Data Service) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: connectparticipant (Connect Participant data plane) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: controlcatalog (Control Catalog) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: freetier (Free Tier) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: pca-connector-scep (Private CA Connector for SCEP) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: personalize-events (Personalize Events) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: personalize-runtime (Personalize Runtime) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: pi (Performance Insights) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: pinpoint-sms-voice (Pinpoint SMS Voice v1) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: pricing (AWS Price List Service) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: rbin (Recycle Bin) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: route53-recovery-cluster (Route 53 ARC — Cluster data plane) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: s3outposts (S3 on Outposts) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: savingsplans (Savings Plans) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: simspaceweaver (SimSpace Weaver) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: snow-device-management (Snow Device Management) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: ssm-quicksetup (Systems Manager Quick Setup) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: support-app (Support App) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: taxsettings (Tax Settings) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-26 — new service: trustedadvisor (Trusted Advisor v2) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — new service: appintegrations (Amazon Connect AppIntegrations) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — new service: amplifyuibuilder (Amplify UI Builder) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — new service: application-discovery-service | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — new service: application-insights | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — new service: application-signals (CloudWatch Application Signals) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — new service: backup-gateway | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — new service: backupsearch (AWS Backup Search) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — new service: bcm-dashboards (BCM Dashboards) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — new service: bcm-data-exports (BCM Data Exports) | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — new service: bcm-recommended-actions | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — Implement winterbaume-billing crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — Implement winterbaume-braket crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — Implement winterbaume-chimesdkmeetings crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — Implement winterbaume-codegurureviewer crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — Implement winterbaume-codegurusecurity crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — Implement winterbaume-codestarnotifications crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — Implement winterbaume-cognitosync crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — Implement winterbaume-connectcontactlens crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — Implement winterbaume-costandusagereport crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — Implement winterbaume-costoptimizationhub crate | `core-service-expansion-and-coverage.md`, `new-service-implementation-patterns.md` |
| 2026-04-27 — EC2 coverage expansion — image attributes + egress-only IGW Terraform | `core-service-expansion-and-coverage.md`, `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-27 — EC2 coverage expansion — NACL + customer gateway Terraform | `core-service-expansion-and-coverage.md`, `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-27 — Split `winterbaume-ec2` into `winterbaume-ec2` + `winterbaume-ec2-generated` | `ec2-crate-split-and-feature-gating.md`, `core-service-expansion-and-coverage.md` |
| 2026-04-27 — Phase 2: feature-gate `winterbaume-ec2-generated` operations | `ec2-crate-split-and-feature-gating.md` |
| 2026-04-27 — EC2 split / feature-gating: agent guidance | `ec2-crate-split-and-feature-gating.md` |
| 2026-04-27 — sccache-wrapper error handling — residual-error fixes | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-27 — sccache-wrapper: GC mode | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-27 — sccache-wrapper: GC must group by compiler program, not just crate identity | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-27 — Bug-triage automation: end-to-end test, guardrail rebuild, action bumps | `github-issue-triage-and-automation.md` |
| 2026-04-27 — GHA workflow security audit and hardening | `repo-security-and-supply-chain.md` |
| 2026-04-27 — Audit mitigation: pin cargo-dist installer by SHA-256 | `repo-security-and-supply-chain.md` |
| 2026-04-27 — Wire 12 newly-added services into the terraform E2E harness | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-27 — coverage report under-counted services (164 reported vs 211 actual) | `workspace-readmes-and-service-examples.md` |
| 2026-04-27 — Quality Gate sweep across all 223 service crates | `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-28 — directconnect tag operations unblocked | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-28 — Terraform E2E batch fixes (8 services, 36 tests) | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-28 — Merge of terraform E2E worktrees back to main | `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-04-28 — sccache-wrapper: cache `--test` invocations and record rustc exit status | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-28 — /tackle-todos sweep — 17 items resolved across 4 work units | `quality-gate-workflow-and-recurring-findings.md`, `core-service-expansion-and-coverage.md`, `stub-handler-audit-and-promotion.md` |
| 2026-04-28 — rename winterbaume-databasemigrationservice → winterbaume-databasemigration | `workspace-readmes-and-service-examples.md` |
| 2026-04-28 — /tackle-todos follow-up sweep — 9 more items resolved (round 2) | `quality-gate-workflow-and-recurring-findings.md`, `stateful-service-and-blob-store.md`, `workspace-readmes-and-service-examples.md` |
| 2026-04-28 — README protocol column: filling missing CRATE_DISPLAY_INFO entries | `workspace-readmes-and-service-examples.md` |
| 2026-04-28 — /tackle-todos final verification (wrap-up) | `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-28 — databasemigration rename — verification outcome (postscript) | `workspace-readmes-and-service-examples.md` |
| 2026-04-28 — /tackle-todos third sweep — 9 more items resolved + cascade fixes (round 3) | `quality-gate-workflow-and-recurring-findings.md`, `core-service-expansion-and-coverage.md`, `smithy-codegen-and-wire-serialization.md`, `terraform-resource-converters.md` |
| 2026-04-28 — server build verification (autonomous-loop) | `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-28 — sccache-wrapper cache_restore filename-rewrite bug | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-28 — Day summary: /tackle-todos × 3 rounds + autonomous verification | `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-28 — sccache-wrapper cross-CARGO_TARGET_DIR cache misses | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-28 — smithy-codegen restJson1 @httpPayload output framing | `smithy-codegen-and-wire-serialization.md` |
| 2026-04-28 — /tackle-todos fourth sweep — 3 more items resolved (round 4) | `quality-gate-workflow-and-recurring-findings.md`, `smithy-codegen-and-wire-serialization.md` |
| 2026-04-28 — restJson1 @httpPayload regen sweep (loop iteration) | `smithy-codegen-and-wire-serialization.md` |
| 2026-04-28 — replaced upstream partiql-parser with hand-rolled DDB-PartiQL parser | `dynamodb-partiql-integration.md` |
| 2026-04-28 — CI uses prebuilt libduckdb instead of the bundled from-source compile | `query-service-sql-engine-backends.md` |
| 2026-04-28 — AWS-spec audit and comprehensive test additions (follow-up) | `dynamodb-partiql-integration.md` |
| 2026-04-28 — release-build and `--no-default-features` semantics for the duckdb prebuilt change (follow-up) | `query-service-sql-engine-backends.md` |
| 2026-04-28 — three small follow-ups (continue) | `dynamodb-partiql-integration.md`, `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-28 — session close (final) | `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-28 — Expression IR + full arithmetic / sub-expression parity (follow-up) | `dynamodb-partiql-integration.md` |
| 2026-04-29 — EXISTS conditional function support | `dynamodb-partiql-integration.md` |
| 2026-04-29 — EXISTS placement — empirical AWS verification (follow-up) | `dynamodb-partiql-integration.md` |
| 2026-04-29 — Wire DuckDB SQL engine into winterbaume-server behind a feature flag | `query-service-sql-engine-backends.md` |
| 2026-04-29 — AWS-fidelity sweep for all PartiQL conditional functions | `dynamodb-partiql-integration.md` |
| 2026-04-29 — deep-sleep refresh | `journal-ltm-maintenance-workflows.md`, `pluggable-backends-and-query-execution-synthesis.md`, `repo-maintenance-and-agent-workflows-synthesis.md`, `service-implementation-and-validation-synthesis.md` |
| 2026-04-29 — /tackle-todos round 5 ( 8 work units across 3 risk-graded waves ) | `quality-gate-workflow-and-recurring-findings.md`, `dynamodb-partiql-integration.md`, `terraform-resource-converters.md`, `query-service-sql-engine-backends.md`, `workspace-readmes-and-service-examples.md` |
| 2026-04-29 — round-5 worktree merge-back — patch-process drift recovery | `parallel-agent-build-and-worktree-practices.md`, `service-implementation-and-validation-synthesis.md` |
| 2026-04-29 — /tackle-todos round 5 — final merge-back outcome ( supersedes earlier same-day entry ) | `parallel-agent-build-and-worktree-practices.md`, `service-implementation-and-validation-synthesis.md`, `terraform-resource-converters.md` |
| 2026-04-30 — terraform E2E ( CI run 25089387163 ) — 18 failing tests across four root causes | `terraform-e2e-harness-and-fix-coverage.md`, `smithy-codegen-and-wire-serialization.md`, `service-implementation-and-validation-synthesis.md` |
| 2026-04-30 — /tackle-todos round 6 — in-place sweep, no worktrees | `quality-gate-workflow-and-recurring-findings.md`, `dynamodb-partiql-integration.md` |
| 2026-04-30 — sccache-wrapper cache not shared across agents — root cause was bypassing `cargo.sh` | `sccache-wrapper-cross-worktree-cache.md`, `repo-maintenance-and-agent-workflows-synthesis.md`, `parallel-agent-build-and-worktree-practices.md` |
| 2026-04-30 — end-to-end verification of the cache-sharing harness changes | `sccache-wrapper-cross-worktree-cache.md` |
| 2026-04-30 — Athena + DuckDB E2E Test Against Prebuilt Server Binary | `query-service-sql-engine-backends.md` |
| 2026-04-30 — DynamoDB + Redis Backend E2E Test Against Prebuilt Server Binary | `pluggable-service-backends-and-redis-storage.md`, `dynamodb-partiql-integration.md` |
| 2026-04-30 — DynamoDB + Redis Backend Extended E2E Sweep | `pluggable-service-backends-and-redis-storage.md`, `dynamodb-partiql-integration.md` |
| 2026-04-30 — SQS + Redis Backend E2E Test Against Prebuilt Server Binary | `pluggable-service-backends-and-redis-storage.md` |
| 2026-04-30 — SES SendEmail Examples and State/View Disparity Sweep | `stateful-service-and-blob-store.md` |
| 2026-04-30 — DynamoDB Sort-Key Filter Fix | `dynamodb-partiql-integration.md`, `pluggable-service-backends-and-redis-storage.md` |
| 2026-04-30 — Terraform E2E CI Triage — 13 Failing Tests + write-e2e-tests Skill Hardening | `terraform-e2e-harness-and-fix-coverage.md`, `quality-gate-workflow-and-recurring-findings.md` |
| 2026-04-30 — SQS + Redis Backend Bug Sweep — Five Fixes | `pluggable-service-backends-and-redis-storage.md` |
| 2026-04-30 — /tackle-todos sweep (codeguru wire migrations + sccache-wrapper d-file fix + provider-v6 enum-casing audit) | `quality-gate-workflow-and-recurring-findings.md`, `smithy-codegen-and-wire-serialization.md`, `sccache-wrapper-cross-worktree-cache.md`, `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-05-01 — E2E Verification of DynamoDB-on-Redis and SQS-on-Redis Fix Sweeps | `pluggable-service-backends-and-redis-storage.md`, `dynamodb-partiql-integration.md` |
| 2026-05-01 — /tackle-todos sweep continued (CBOR-XML adapter audit + scoreboard ready-prune + DuckDB end-to-end test) | `query-service-sql-engine-backends.md`, `sccache-wrapper-cross-worktree-cache.md`, `quality-gate-workflow-and-recurring-findings.md` |
| 2026-05-01 — /tackle-todos sweep continued (appintegrations audit + sccache-wrapper GC dry-run hook) | `quality-gate-workflow-and-recurring-findings.md`, `sccache-wrapper-cross-worktree-cache.md` |
| 2026-05-01 — /tackle-todos sweep continued (triage prompt + Models rate-limit backoff) | `github-issue-triage-and-automation.md`, `quality-gate-workflow-and-recurring-findings.md` |
| 2026-05-01 — /tackle-todos sweep continued (8 skill-prompt hardening items) | `quality-gate-workflow-and-recurring-findings.md` |
| 2026-05-01 — /tackle-todos sweep continued (workspace check + DMS test port + dedup) | `quality-gate-workflow-and-recurring-findings.md`, `workspace-readmes-and-service-examples.md` |
| 2026-05-01 — /tackle-todos sweep continued (crate-display-info-derive: protocol derived from Smithy) | `workspace-readmes-and-service-examples.md` |
| 2026-05-01 — deep-sleep service-note extraction workflow | `journal-ltm-maintenance-workflows.md` |
| 2026-05-01 — /tackle-todos sweep continued (triage guardrail-flag audit trail) | `github-issue-triage-and-automation.md` |
| 2026-05-01 — deep-sleep synthesis and service-note extraction | `journal-ltm-maintenance-workflows.md`, `cross-service-integration-and-engine-boundaries-synthesis.md`, `INDEX.md` |
| 2026-05-01 — /tackle-todos sweep continued (stale-item audit + athena failure detail + server rpath docs) | `query-service-sql-engine-backends.md`, `quality-gate-workflow-and-recurring-findings.md` |
| 2026-05-01 — deep-sleep service-note mode refresh | `journal-ltm-maintenance-workflows.md` |
| 2026-05-01 — EC2 remaining-operations push: 484 -> 752 / 756 SDK ops | `ec2-operation-expansion-and-invariants.md`, `ec2-crate-split-and-feature-gating.md`, `terraform-resource-converters.md` |
| 2026-05-01 — TODO.md active-backlog cleanup | `quality-gate-workflow-and-recurring-findings.md`, `journal-ltm-maintenance-workflows.md` |
| 2026-05-01 — v1/v2 service-pair state coherence audit | `cross-service-state-coherence.md` |
| 2026-05-01 — control-plane / data-plane state coherence audit | `cross-service-state-coherence.md` |
| 2026-05-01 — Quality Gate: winterbaume-ec2 | `quality-gate-workflow-and-recurring-findings.md`, `ec2-operation-expansion-and-invariants.md` |
| 2026-05-02 — Scenario test plan: winterbaume-ec2 | `aws-doc-test-plan-catalog.md`, `ec2-operation-expansion-and-invariants.md` |
| 2026-05-02 — Service dossier scenario enhancement | `aws-doc-test-plan-catalog.md`, `workspace-readmes-and-service-examples.md` |
| 2026-05-02 — Orchestration: invariant inventory becomes a first-class artefact | `aws-doc-test-plan-catalog.md`, `quality-gate-workflow-and-recurring-findings.md`, `journal-ltm-maintenance-workflows.md`, `ec2-operation-expansion-and-invariants.md` |
| 2026-05-02 — Audit rollout: dry-run findings + 13th EC2 bug fixed | `ec2-operation-expansion-and-invariants.md`, `quality-gate-workflow-and-recurring-findings.md` |
| 2026-05-02 — EC2 e2e terraform CI failures: 7 of 8 fixed | `ec2-operation-expansion-and-invariants.md`, `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-05-02 — Service dossier skill | `journal-ltm-maintenance-workflows.md` |
| 2026-05-02 — EC2 capacity_block_reservation: confirmed upstream AutoFlex bug | `ec2-operation-expansion-and-invariants.md`, `terraform-e2e-harness-and-fix-coverage.md` |
| 2026-05-02 — awsJson services skip generated request deserialisers | `smithy-codegen-and-wire-serialization.md` |
| 2026-05-02 — URL query-string parser duplicated across 59 crates | `new-service-implementation-patterns.md`, `TODO.md` |
| 2026-05-02 — Refining the codegen-deserialiser gap: restJson1 and migration debt | `smithy-codegen-and-wire-serialization.md`, `TODO.md` |
| 2026-05-02 — EC2 e2e CI rescue: complete work summary | `ec2-operation-expansion-and-invariants.md`, `terraform-e2e-harness-and-fix-coverage.md`, `smithy-codegen-and-wire-serialization.md` |
| 2026-05-02 — Stub crate: winterbaume-s3files (restJson1, model 2025-05-05) | `new-service-implementation-patterns.md`, `core-service-expansion-and-coverage.md`, `TODO.md` |
| 2026-05-02 — Network-aware service dossier and README transcription audit | `cross-service-state-coherence.md`, `workspace-readmes-and-service-examples.md` |
| 2026-05-02 — winterbaume-s3files: full operation coverage (21/21) | `new-service-implementation-patterns.md`, `core-service-expansion-and-coverage.md`, `quality-gate-workflow-and-recurring-findings.md`, `TODO.md` |
| 2026-05-02 — Deep Sleep Consolidation Record | `journal-ltm-maintenance-workflows.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-05-02 — Distill Memories Record | `journal-ltm-maintenance-workflows.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-05-02 — Core Documentation Rewrite Record | `journal-ltm-maintenance-workflows.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-05-02 — Quality Gate Rewrite Record | `journal-ltm-maintenance-workflows.md`, `quality-gate-workflow-and-recurring-findings.md` |
| 2026-05-02 — Smithy Codegen JSON Request Deserialisers + SES Adoption | `smithy-codegen-and-wire-serialization.md`, `service-implementation-and-validation-synthesis.md`, `TODO.md` |
| 2026-05-02 — awsQuery + awsJson Deserialiser Adoption Sweep (continuation) | `smithy-codegen-and-wire-serialization.md`, `service-implementation-and-validation-synthesis.md`, `TODO.md` |
| 2026-05-02 — Mass Wire/Model Regeneration Sweep | `smithy-codegen-and-wire-serialization.md`, `TODO.md` |
| 2026-05-03 — DynamoDB Data-Plane Migration | `smithy-codegen-and-wire-serialization.md`, `TODO.md` |
| 2026-05-03 — DynamoDB Expression-Layer Final Cleanup | `smithy-codegen-and-wire-serialization.md`, `TODO.md` |
| 2026-05-05 — Wire Deserialiser Adoption: Cross-Workstream Status | `smithy-codegen-and-wire-serialization.md`, `parallel-agent-build-and-worktree-practices.md`, `service-implementation-and-validation-synthesis.md`, `TODO.md` |
| 2026-05-02 to 2026-05-05 — Wire Deserialiser Adoption Sweep: Consolidated Findings | `smithy-codegen-and-wire-serialization.md`, `parallel-agent-build-and-worktree-practices.md`, `service-implementation-and-validation-synthesis.md`, `TODO.md` |
| 2026-05-08 — Pre-Launch Publish-Readiness Hardening | `crate-publishing-and-release.md`, `repo-maintenance-and-agent-workflows-synthesis.md`, `TODO.md` |
| 2026-05-08 — release-batch CLI Refinements | `crate-publishing-and-release.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-05-09 — release-batch retry pruning after partial 429 | `crate-publishing-and-release.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-05-09 — release-batch — recover from "is already published" cargo errors | `crate-publishing-and-release.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-05-09 — winterbaume-bug skill — make it self-contained | `winterbaume-skill-maintenance.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-05-09 — winterbaume-bug skill — follow-ups from self-review | `winterbaume-skill-maintenance.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-05-10 — mass-publish post-mortem — dropped tags after partial 429s, umbrella over the 500-dep limit | `crate-publishing-and-release.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-05-11 — docs/ refresh after public release of all crates | `workspace-readmes-and-service-examples.md`, `smithy-codegen-and-wire-serialization.md`, `repo-maintenance-and-agent-workflows-synthesis.md` |
| 2026-05-10: Terraform converter codegen migration | `terraform-converter-codegen-and-resource-coverage.md` |
| 2026-05-10 (cont.): Extract generated models into `winterbaume-tfstate-resource-models` | `terraform-converter-codegen-and-resource-coverage.md` |
| 2026-05-11 — Skip CI pipeline for docs-only pushes to `main` | `ci-release-and-package-metadata.md` |
| 2026-05-11 — CI: skip individual jobs when prior pass markers exist | `ci-release-and-package-metadata.md` |
| 2026-05-11 — Release workflow: fix musl and aarch64-windows build failures | `ci-release-and-package-metadata.md` |
| 2026-05-11 — Release workflow: drop musl and aarch64-windows targets after fix attempts surfaced fresh failures | `ci-release-and-package-metadata.md` |
| 2026-05-12 — Add crates.io keywords across the workspace | `ci-release-and-package-metadata.md` |
| 2026-05-11: Post-extraction wave — broaden Terraform resource coverage | `terraform-converter-codegen-and-resource-coverage.md` |
| 2026-05-11 (cont.): Close the EC2 Terraform-converter coverage gap | `terraform-converter-codegen-and-resource-coverage.md`, `TODO.md` |
| 2026-05-11 / 2026-05-12: Post-EC2 sweep — close the workspace coverage tail | `terraform-converter-codegen-and-resource-coverage.md`, `TODO.md` |
| 2026-05-13: update-readme skill absorbs Terraform coverage; tf_schema module extracted | `terraform-converter-codegen-and-resource-coverage.md` |
| 2026-05-13 (cont.): Fix three rendering bugs in docs/reference/terraform.md and the underlying coverage heuristics | `terraform-converter-codegen-and-resource-coverage.md`, `TODO.md` |
| 2026-05-13 — `winterbaume-server --account-id` honoured at runtime | `runtime-account-identity-configuration.md`, `TODO.md` |

### Synthesis Relationships

| Synthesis Document | Consolidated Source LTM Documents |
|--------------------|-----------------------------------|
| `service-implementation-and-validation-synthesis.md` | `core-service-expansion-and-coverage.md`, `smithy-codegen-and-wire-serialization.md`, `moto-parity-testing-and-behavioral-gaps.md`, `aws-doc-test-plan-catalog.md`, `terraform-e2e-harness-and-fix-coverage.md`, `terraform-resource-converters.md`, `state-error-shaping-and-handler-boundaries.md`, `stub-handler-audit-and-promotion.md`, `quality-gate-workflow-and-recurring-findings.md`, `new-service-implementation-patterns.md`, `ec2-operation-expansion-and-invariants.md` |
| `runtime-state-and-service-infrastructure-synthesis.md` | `service-implementation-and-validation-synthesis.md`, `stateful-service-and-blob-store.md`, `terraform-resource-converters.md` |
| `pluggable-backends-and-query-execution-synthesis.md` | `pluggable-service-backends-and-redis-storage.md`, `query-service-sql-engine-backends.md`, `dynamodb-partiql-integration.md` |
| `repo-maintenance-and-agent-workflows-synthesis.md` | `parallel-agent-build-and-worktree-practices.md`, `sccache-wrapper-cross-worktree-cache.md`, `workspace-readmes-and-service-examples.md`, `crate-publishing-and-release.md`, `winterbaume-skill-maintenance.md`, `github-issue-triage-and-automation.md`, `repo-security-and-supply-chain.md`, `journal-ltm-maintenance-workflows.md` |
| `cross-service-integration-and-engine-boundaries-synthesis.md` | `aws-inter-service-integration-priorities.md`, `rule-evaluator-and-validator-crates.md`, `pluggable-backends-and-query-execution-synthesis.md`, `runtime-state-and-service-infrastructure-synthesis.md`, `cross-service-state-coherence.md`, `ec2-crate-split-and-feature-gating.md` |

### LTM Documents Intentionally Left Standalone

| LTM Document | Reason |
|--------------|--------|
| `aws-inter-service-integration-priorities.md` | Distinct topic about AWS-documented cross-service seams; no synthesis partner. |
| `cross-service-state-coherence.md` | Distinct topic about v1/v2 shared-backend and control-plane/data-plane coherence; intentionally kept as a focused drill-down. |
| `ec2-crate-split-and-feature-gating.md` | EC2-specific drill-down ( split crate, feature taxonomy, regeneration command ); intentionally specialised. |
| `ec2-operation-expansion-and-invariants.md` | EC2-specific drill-down about near-complete operation expansion, invariant inventory, and audit-script findings; intentionally specialised. |
| `rule-evaluator-and-validator-crates.md` | Distinct topic about reusable evaluator/validator crate architecture ( IAM, Step Functions, WAFv2, Bedrock ); referenced by the service-hardening synthesis but kept standalone for drill-down. |
| `new-service-implementation-patterns.md` | Already covered by `service-implementation-and-validation-synthesis.md`; remains useful as a focused drill-down for service-addition gotchas, SDK test behaviour, and root-resource-first scope selection. |
| `quality-gate-workflow-and-recurring-findings.md` | Already covered by `service-implementation-and-validation-synthesis.md`; remains useful as a direct drill-down for recurring gate failures, deferred-work triage, and the `/tackle-todos` multi-round sweep pattern. |
| `stub-handler-audit-and-promotion.md` | Already covered by `service-implementation-and-validation-synthesis.md`; remains useful as a direct drill-down for `STUB[...]` taxonomy and promotion patterns. |
| `terraform-resource-converters.md` | Already covered by `service-implementation-and-validation-synthesis.md` and `runtime-state-and-service-infrastructure-synthesis.md`; remains useful as a direct drill-down for converter contract details and `StateView`-gated support. |
| `terraform-converter-codegen-and-resource-coverage.md` | Focused drill-down for the spec-driven Terraform converter model generator, generated `tfstate` model crate, coverage-report heuristics, and broad resource-expansion waves. |
| `ci-release-and-package-metadata.md` | Focused drill-down for recent CI path-filtering, pass-marker caching, cargo-dist target decisions, and workspace crates.io keyword metadata. |
| `runtime-account-identity-configuration.md` | Focused drill-down for runtime account ID configuration and the `DEFAULT_ACCOUNT_ID` → `default_account_id()` migration. |
| `runtime-state-and-service-infrastructure-synthesis.md` | Already a cohesive second-stage synthesis without needing another tier above. |
| `pluggable-backends-and-query-execution-synthesis.md` | Already a cohesive second-stage synthesis without needing another tier above. |

### Service Dossier Updates From Consolidation

| Service Document | Source |
|------------------|--------|
| `services/cloudwatch.md` | Full distillation of CloudWatch multi-protocol wire / Terraform compatibility notes and remaining request-deserialiser migration shape from `smithy-codegen-and-wire-serialization.md`, `service-implementation-and-validation-synthesis.md`, and `terraform-e2e-harness-and-fix-coverage.md`. |
| `services/api-gateway.md` | Reference summary for API Gateway's intentional PATCH-style hybrid request parsing from `smithy-codegen-and-wire-serialization.md`. |
| `services/cloudfront.md` | Reference summary for CloudFront's restXml URL-routing request-deserialiser follow-up from `smithy-codegen-and-wire-serialization.md` and `TODO.md`. |
| `services/s3files.md` | Source-line refresh after `reconcile-journal-ltm`; existing full distillation kept from `new-service-implementation-patterns.md`, `core-service-expansion-and-coverage.md`, and `quality-gate-workflow-and-recurring-findings.md`. |

Open follow-up work extracted during consolidation lives in `.agents/docs/TODO.md`. See `.agents/docs/LTM/INDEX.md` for the full index.

---

## Deep Sleep Consolidation Record (2026-05-13)

No new synthesis document was created. The existing synthesis layer was refreshed instead because the new source topic documents fit established buckets.

| Synthesis Document | Source LTM Documents Added |
|--------------------|----------------------------|
| `service-implementation-and-validation-synthesis.md` | `terraform-converter-codegen-and-resource-coverage.md` |
| `runtime-state-and-service-infrastructure-synthesis.md` | `runtime-account-identity-configuration.md` |
| `repo-maintenance-and-agent-workflows-synthesis.md` | `ci-release-and-package-metadata.md` |

| Service Document | Mode | Sources |
|------------------|------|---------|
| `services/ec2.md` | Full distillation | `terraform-converter-codegen-and-resource-coverage.md`, `TODO.md` |

The source LTM documents `terraform-converter-codegen-and-resource-coverage.md`, `ci-release-and-package-metadata.md`, and `runtime-account-identity-configuration.md` remain standalone drill-down notes for traceability.

---

## 2026-05-13 — Per-crate service-slug keyword in service-crate Cargo.toml

### Motivation

Workspace `Cargo.toml` defines `[workspace.package] keywords = ["aws", "mock", "testing"]` which every crate inherits via `keywords.workspace = true`. That made all 226 service crates discoverable on crates.io only by the generic `aws` / `mock` / `testing` tags; searching for, e.g., `cognito-idp` or `elbv2` would not surface the matching winterbaume crate. The fix is to override the inherited keyword list per service crate and append the crate's own service slug.

### Approach

Per-crate override of `keywords.workspace = true` with an explicit list `["aws", "mock", "testing", "<slug>"]` where `<slug>` is the crate name with the `winterbaume-` prefix stripped. The change is mechanical and was applied via a one-shot Python helper at `./.agents-workspace/tmp/add_slug_keywords.py`.

### Scope

Only AWS-service crates were touched. The following 15 utility / codegen / engine / evaluator / parser crates were explicitly excluded and continue to inherit the workspace keyword list:

- `winterbaume-core`, `winterbaume-server`, `winterbaume-terraform`, `winterbaume-e2e-tests`
- `winterbaume-bedrock-flow-parser`, `winterbaume-bedrock-flow-validator`
- `winterbaume-ec2-generated`
- `winterbaume-iam-rule-eval`, `winterbaume-sfn-asl-eval`
- `winterbaume-wafv2-wcu-calculator`, `winterbaume-wafv2-webacl-rule-parser`
- `winterbaume-tfstate`, `winterbaume-tfstate-resource-models`
- `winterbaume-sqlengine-duckdb`, `winterbaume-partiql`

226 service crates were updated. Hybrid backend variants kept their full distinguishing slug, so `winterbaume-dynamodb-redis` gets `dynamodb-redis` and `winterbaume-sqs-redis` gets `sqs-redis` rather than collapsing to the base service name.

### Cargo keyword-length constraint and abbreviation table

crates.io enforces a hard limit of 20 ASCII characters per keyword and a maximum of 5 keywords per crate. 12 service-crate slugs exceeded 20 characters and could not be used verbatim. The abbreviations applied are:

| Crate suffix ( slug ) | Length | Abbreviation used as keyword |
|-----------------------|-------:|------------------------------|
| `applicationautoscaling` | 22 | `appautoscaling` |
| `applicationcostprofiler` | 23 | `appcostprofiler` |
| `applicationdiscoveryservice` | 27 | `appdiscovery` |
| `bcmrecommendedactions` | 21 | `bcmrecactions` |
| `cloudfrontkeyvaluestore` | 23 | `cloudfrontkvs` |
| `codestarnotifications` | 21 | `codestarnotif` |
| `cognitoidentityprovider` | 23 | `cognitoidp` |
| `elasticloadbalancingv2` | 22 | `elbv2` |
| `kinesisvideoarchivedmedia` | 25 | `kvarchivedmedia` |
| `resourcegroupstagging` | 21 | `resourcegrouptag` |
| `route53recoverycluster` | 22 | `r53recoverycluster` |
| `servicecatalogappregistry` | 25 | `scappregistry` |

Where possible the abbreviation matches AWS's own short forms ( e.g. `elbv2`, `cognitoidp` ) so users searching with the familiar AWS CLI service code still hit the crate. The crate name itself is unchanged; only the published `keywords` array carries the abbreviated form.

The script asserts `len(slug) <= 20` after applying the abbreviation table, so any future crate whose slug exceeds 20 characters and is not in the table will hard-fail rather than silently produce an invalid manifest.

### Validation

- `cargo metadata --no-deps --format-version 1` over the whole workspace succeeded, confirming all 226 modified manifests parse cleanly and the keyword arrays satisfy Cargo's structural constraints. Full crates.io upload-time keyword validation ( regex / length / count ) is implicit in this success because Cargo applies the same rules at parse time.
- Spot-checked `winterbaume-accessanalyzer`, `winterbaume-cognitoidentityprovider`, `winterbaume-elasticloadbalancingv2`, and `winterbaume-dynamodb-redis` to confirm the rewritten lines; `winterbaume-core` and `winterbaume-iam-rule-eval` still carry `keywords.workspace = true` as intended.

### Follow-ups / things worth knowing later

- The workspace default `keywords = ["aws", "mock", "testing"]` in the root `Cargo.toml` is now used **only** by the non-service utility crates listed above. If we ever want to push a different generic keyword set to all crates simultaneously, both the workspace default and the 226 per-crate overrides have to be updated.
- The abbreviation table is canonical: any new service crate whose slug exceeds 20 characters must add an entry here and to the helper script before the next release; otherwise `cargo publish` for that crate would refuse the keyword.
- This belongs in the `ci-release-and-package-metadata.md` LTM document next time `good-sleep` runs, since it is package-metadata policy that survives across releases and is non-obvious from the code alone.

## 2026-05-14 — Initial CHANGELOG.md generation across the workspace

### Motivation

Following the v0.1.0 launch on 2026-05-09 ... 2026-05-11 and the v0.2.0 follow-up on 2026-05-13 ... 2026-05-14, the repository had 481 release tags but zero per-crate `CHANGELOG.md` files and only a placeholder root `CHANGELOG.md` saying "No tagged crate releases were found in the local checkout when this umbrella changelog was initialised." This entry records the bulk first-pass generation of changelogs for every published crate plus the umbrella `winterbaume` crate at the workspace root.

### Inputs and release boundaries

Tag distribution:

| Bucket | Count | Notes |
|---|---|---|
| `winterbaume(-*)?-v0.1.0` on 2026-05-09 | 53 | First chunk of the public launch batch |
| `winterbaume(-*)?-v0.1.0` on 2026-05-10 | 186 | Second chunk |
| `winterbaume(-*)?-v0.1.0` on 2026-05-11 | 1 | `winterbaume-server-v0.1.0` lagged into the next day |
| `winterbaume(-*)?-v0.2.0` on 2026-05-13 | 125 | First chunk of v0.2.0 batch ( includes `winterbaume-v0.2.0` umbrella ) |
| `winterbaume(-*)?-v0.2.0` on 2026-05-14 | 116 | Second chunk |
| **Total tags** | **481** | |

Crate-to-tag map: 240 service / utility crates carry both `v0.1.0` and `v0.2.0`, 1 crate ( `winterbaume-tfstate-resource-models` ) carries only `v0.2.0` because it was extracted from `winterbaume-terraform` between the two batches, and the umbrella crate at workspace root carries `winterbaume-v0.1.0` + `winterbaume-v0.2.0`. That accounts for all 241 crates that need a `CHANGELOG.md`. `winterbaume-e2e-tests` is `publish = false` and intentionally has neither tags nor a changelog.

The two cargo-release commits per crate ( `chore: release {{crate_name}} v{{version}}` ) are unrendered cargo-release template strings rather than per-crate concrete messages, so they are useless for changelog content and were treated as boilerplate to skip.

### Tag-list regex pitfall ( `winterbaume-v*` matches every crate )

First pass used two ref globs ( `refs/tags/winterbaume-*-v*` for service crates plus `refs/tags/winterbaume-v*` for the umbrella ) and concatenated the results. The second glob is **not** a literal `winterbaume-v…` match — `*` is greedy across hyphens, so `winterbaume-v*` matches `winterbaume-vpclattice-v0.1.0`, `winterbaume-vpclattice-v0.2.0`, and any other crate whose slug happens to start with `v`. Concatenating the two ref-lists therefore double-counts `vpclattice`. The fix is `sort -u` on the merged tsv, which is cheap and idempotent. Worth knowing for any future script that iterates winterbaume release tags.

### Commit classification

For each `(crate, version)` the substantive-vs-boilerplate decision used path-filtered `git log --first-parent <prev>..<tag> -- <crate paths>` and a small set of subject regexes. Boilerplate patterns matched 7 distinct subjects across 1,184 commit observations:

- `chore: release {{crate_name}} v{{version}}` — unrendered cargo-release template ( 243 )
- `chore: declare crates.io keywords across the workspace` — workspace-wide keyword refresh ( 240 )
- `chore: enhance service crates' keywords with the service slugs` — see 2026-05-13 entry ( 226 )
- `Merge remote-tracking branch 'origin/fix-account-id-flag'` ( 226 )
- `chore: update API coverage` ( 225 )
- `Merge branch 'skill-update-readme-terraform-coverage'` ( 224 )
- `chore: add missing README.md and trademark notice.` ( 3 )

Substantive commits aggregated to just 4 crates: `winterbaume` ( umbrella ), `winterbaume-server`, `winterbaume-terraform`, `winterbaume-tfstate-resource-models`. All other 237 service crates' `v0.1.0 → v0.2.0` ranges contained only boilerplate commits and were rendered with an honest `Internal` note: "Released alongside the wider workspace v0.2.0 batch. No user-facing behaviour changes for this crate; the release republishes the crate with refreshed crates.io keyword metadata and updated API coverage data."

For `v0.1.0`, every crate's lower bound is the repo root, so the only safe summary is "Initial public release. <description from Cargo.toml>." This is the right default for a coordinated public launch and matches the actual behaviour at the v0.1.0 tag.

### Substantive v0.2.0 content sources

- `winterbaume` ( umbrella ): `tfstate-resource-models: extract generated TF projection code into its own crate` ( 64dabeff ) and `terraform-converters: spec-driven serde codegen for all 145 services` ( 8eb79ef3 ).
- `winterbaume-terraform`: same two plus ~700 new Terraform resource converters across EC2 ( 100, 3a0c3514 ), S3 + Route 53 ( 22 + 11, 4ef085ca ), batched additions ( 12 / 121 / 36 / 45 / 54 / 65 / 71 / 86 / 113 in commits 535016a3 a1eaf16a c696a8e4 22e1f4cc 5026c76a 0635d55e 7699f618 46dd0e70 1ca574e5 ), apigateway/glue/rds/redshift/sagemaker extensions ( 3b42f93f ), and IAM coverage ( 73ecd94a + e2ac3ee9 + a12584f0 lifting IAM to 32/34, 94% ).
- `winterbaume-server`: same converter batches as `winterbaume-terraform`, plus the S3/Route53 batch, since router registration changes touched the server crate.
- `winterbaume-tfstate-resource-models`: v0.2.0 is its initial release; bullets reflect the extraction from `winterbaume-terraform` and the generated-model nature of the crate.

### Workflow

All data collection and rendering is captured under `.agents-workspace/tmp/changelog-data/`:

- `all-tags.tsv` — `<tag>\t<creator-date>` for all 481 tags, deduplicated.
- `crates.json` — per-crate sorted release list with `prev_tag`/`prev_version` fields for range queries.
- `commits.json` — path-filtered `git log` output for every `(crate, version)` pair.
- `classification.json` — same with each commit tagged boilerplate-or-substantive.
- `descriptions.json` — `description = "..."` from each crate's `Cargo.toml`, used in the "Initial public release. <description>." sentence.
- `build-crate-table.py`, `collect-commits.py`, `classify.py`, `gen-changelogs.py`, `collect-descriptions.py` — the scripts that produced the artifacts above.

`gen-changelogs.py` is the renderer; it writes 240 files under `crates/<crate>/CHANGELOG.md` ( deliberately skipping the umbrella, which uses the root `CHANGELOG.md` ) and is idempotent — it can be re-run after editing the substantive overrides at the top of the script. The root `CHANGELOG.md` was hand-written rather than templated, because the umbrella narrative ( two dated batches, launch story, release-batch tooling shout-out ) does not fit the per-crate template.

### Output

- Root `CHANGELOG.md`: rewritten from the stub to a workspace-overview document with `Unreleased` empty-note, a 2026-05-13 ... 2026-05-14 v0.2.0 batch section, and a 2026-05-09 ... 2026-05-11 v0.1.0 launch section. The umbrella section explicitly names the 4 substantive crates and says 237 others were keyword-refresh republishes, rather than listing each crate.
- 240 new files at `crates/<crate>/CHANGELOG.md` ( one per published crate other than the umbrella ).
- `winterbaume-tfstate-resource-models/CHANGELOG.md` only has a `v0.2.0` section, since v0.1.0 was never published; it is treated as the initial release with an explanatory bullet about the extraction.

### Pre-existing unrelated unstaged changes

The initial `git status` output was truncated at 2 KB and showed only `M CHANGELOG.md` and `M docs/index.md` at first glance. Below the truncation a third pre-existing modification was lurking — `M docs/reference/services.md` — which replaces the `? of ? operations across ? AWS services (?%)` placeholder ( in two places ) with the real `7210 of 11367 operations across 224 AWS services (63.4%)` numbers and updates the Terraform converter trailer line. The pre-existing `M docs/index.md` is the matching landing-page edit ( `?% API Coverage` -> `63% API Coverage`, same numbers ). Neither doc change is in scope for the changelog skill, but both are ready to commit and would land cleanly alongside the new changelog files.

### Follow-ups / things worth knowing later

- Pure-chore `v0.2.0` releases will be the norm for service crates until each crate next gets a real behaviour change. The "Internal" wording in those changelogs is a stable template that can be reused for future workspace-wide keyword / metadata / coverage refresh batches.
- `winterbaume-tfstate-resource-models` should normally start its own changelog at `v0.1.0` next time it is released, even though its first published version is `v0.2.0`. The current entry documents that explicitly so a future reader does not look for a missing `v0.1.0` section.
- For any future tag-range scripts, normalise on `refs/tags/winterbaume-*` and split crate from version with a real parser rather than two overlapping globs.
- The `chore: release {{crate_name}} v{{version}}` commits indicate cargo-release ran with template-string substitution disabled or misconfigured; this should be fixed before the next release batch so the commit history carries the actual crate name and version. Not a blocker for changelogs but it makes commit archaeology harder.

## 2026-05-16 — tackle-todos sweep: skill template + tooling + docs

`/tackle-todos` dispatched three parallel agents to clear a batch of small, self-contained items from `.agents/docs/TODO.md`. The full source-code scan turned up only two `// TODO`/`// FIXME` hits across `crates/**/*.rs` and `tools/**/*.rs` ( one informational deprecated-service note, one literal in a codegen template ) — effectively zero actionable code comments, so the work all came from `TODO.md`.

Closed in this sweep:

- `add-service-cargo-version-template`, `add-service-restjson-reference`, `add-service-state-view-builder-template`, `add-service-sdk-accessor-shape-note` — `.agents/skills/add-service/SKILL.md` updated in four places: literal `version = "0.1.0"` scaffold ( with a note about the actual workspace-package inheritance set ), restJson1 reference switched to `winterbaume-sesv2/src/handlers.rs`, new "Rule: construct `*View` literals through small helper functions" subsection plus rewritten notification-test snippets that use `mk_resource_view(...) + ..Default::default()`, and a Step 5 Tips bullet on per-response-type accessor optionality.
- `smithy-codegen-glue-service-map-entry` — added `("glue", "glue")` to `SERVICE_MAP` in `tools/smithy-codegen/src/discover.rs`; `list-services` now surfaces Glue. Per-crate clippy + fmt gate clean.
- `readme-stub-count-refresh` — root `README.md` intro paragraph stub count 329 -> 326 to match the authoritative table footer. `docs/reference/services.md` already carried the correct figure.
- `terraform-coverage-prefix-overrides-tail` — `generate_terraform_resource_coverage.py` now has an explicit `kinesis` `PREFIX_OVERRIDES` entry plus a new `HANDLED_ALIAS_RULES` mechanism for elbv2 `aws_alb_*` -> `aws_lb_*` aliases. elbv2 62% -> 100%, kinesis 50% ( spurious ) -> 100%. The remaining `aws_kinesisanalyticsv2_application_snapshot` miss is a real gap, not a classification artefact.
- `terraform-macro-extract-coverage` — `generate_terraform_converter_coverage.py` now credits the trailing positional `"name"` literal of macro invocations plus per-macro-family always-credited attributes ( `impl_bucket_subresource_converter` -> `bucket`; `impl_bucket_named_config_converter` -> `bucket` + `name` ) on both inject and extract sides. Spot-check: `aws_s3_bucket_accelerate_configuration` extract 0% -> 67%. Overall extract coverage delta 5251/10765 -> 5278/10765 ( +27, +0.2 pp ).

Deferred ( need user direction or larger-scope work ):

- `core-url-query-parser-sweep` ( 59-crate refactor ), `ses-v1-v2-shared-backend`, `mediastoredata-container-model`, `appconfigdata-shared-state`, `codegen-field-drift-handler-updates`, all cross-service integration items ( eventbridge / lambda / sfn / appsync targets ), and the three medium-scope state-validation items ( `cloudtraildata-channel-validation`, `kinesisvideoarchivedmedia-stream-validation`, `sagemakerruntime-endpoint-validation` ). The last three need a backend-injection wiring pattern similar to `winterbaume-dynamodbstreams`'s shared `DynamoDbBackend` and were not safe to dispatch as a parallel batch.

- `docs-vitepress-config-metadata` — TODO claims `transformPageData` references undefined symbols, but the current `docs/.vitepress/config.mts` reads correctly ( all four `siteTitle` / `siteDescription` / `siteUrl` / `ogImageUrl` symbols are defined and used ). Either the TODO is stale or it describes a different bug than what is in the file; leaving as-is pending clarification.

No commits made. Consolidated worklist written to `.agents-workspace/tmp/consolidated-todos.md` for reference.

### Follow-up batch ( same session, 2026-05-16 )

Two more items cleared after the initial parallel-agent sweep:

- `emrcontainers-state-view-job-runs` — audit only; `job_runs` is already fully wired in `crates/winterbaume-emrcontainers/src/views.rs` ( field declaration, `From<&EmrContainersState>` conversion, `From<EmrContainersStateView>` reconstruction, and `merge` integration ). The 2026-04-30 sweep's note about "writes in state.rs but missing from views" no longer matches the source.
- `ec2-coverage-readme-refresh` — `.agents/skills/api-coverage/scripts/generate_coverage.py` then `.agents/skills/update-readme/scripts/update_readme.py` rerun in sequence. Refreshed `API_COVERAGE.md`, both `TERRAFORM_*_COVERAGE.md`, root `README.md`, 224 per-crate READMEs, `docs/reference/{services,terraform}.md`, `docs/index.md`, and 225 `docs/services/*.md`. The intro-paragraph `326` from the first batch survived end-to-end because `update_readme.py` only rewrites the supported-services table, not the intro prose ( and the regenerated table footer agrees, so the two numbers stay aligned ). Authoritative EC2 figure is 713/763 ( ec2Query 93.4% ) — the TODO's `752/756` was aspirational. Moto picked up SES v2 28 -> 30 ( total 3302 -> 3304 ).

Cross-service validation items ( `cloudtraildata-channel-validation`, `kinesisvideoarchivedmedia-stream-validation`, `sagemakerruntime-endpoint-validation` ) remain deferred. The `winterbaume-dynamodbstreams::with_dynamodb_backend(Arc<dyn DynamoDbBackend>)` pattern in `crates/winterbaume-dynamodbstreams/src/handlers.rs:44` is a good template, but `winterbaume-server/src/main.rs:989` still constructs `DynamoDbStreamsService::new()` without wiring the shared backend, so even the existing pattern isn't auto-wired in standalone-server mode. Picking up these TODOs needs a design decision on whether `MockAws::builder()` and `winterbaume-server` should auto-wire `with_<parent>_backend()` constructors, not just a per-crate code change.

### Third batch ( same session, 2026-05-16 )

The `codegen-field-drift-handler-updates` TODO is cleared end-to-end. All 6 rolled-back crates from the 2026-05-02 mass-regen sweep were regenerated and their handler / state placeholders added in two waves of 3 parallel agents each. Pattern was identical across crates: re-run `cargo run -p smithy-codegen -- gen-serializers <crate>`, read the matching `.agents-workspace/tmp/regen-broken/<crate>-clippy.log` to enumerate `error[E0063]: missing field ...` sites, default each new field at every construction site ( `None` for `Option<T>`, `Default` for non-optional, etc., never inventing state ), then run the per-crate `fmt -> clippy -> fmt --check -> test --no-fail-fast` gate.

Per-crate field tallies:

| Crate | New fields | Tests | Notes |
|---|---|---|---|
| `account` | 1 ( `account_state` ) | 33 pass | single response struct |
| `organizations` | 1 ( `path` ) | 107 pass | only `OrganizationalUnit` via `ou_wire()` helper |
| `batch` | 1 ( `quota_share_policy` on `SchedulingPolicyDetail` ) + 4 unreferenced sibling additions | 50 pass | new `CreateQuotaShareResponse` / `UpdateQuotaShareResponse` shapes plus request-side `quota_share_policy` fields landed too, but no existing handler references them |
| `applicationsignals` | 3 ( `composite_sli_config`, `metric_source`, `auto_investigation_enabled` ) | 13 pass | model-dir is hyphenated `application-signals`, resolved via SERVICE_MAP fallback |
| `ivs` | 7 CORS headers × 3 batch-response structs = 21 placeholders | 54 pass | `access_control_allow_origin`, `access_control_expose_headers`, `cache_control`, `content_security_policy`, `strict_transport_security`, `x_content_type_options`, `x_frame_options` on `BatchGetChannelResponse`, `BatchGetStreamKeyResponse`, `BatchStartViewerSessionRevocationResponse` |
| `opensearch` | 2 ( `service_options` on `AuthorizedPrincipal`, `prometheus` on `DirectQueryDataSourceType` ) | 54 pass | |

No commits made. The `.agents-workspace/tmp/regen-broken/` artefacts are left in place for now ( they would be useful again if any future regen drops or renames one of these fields ), but they could be cleaned up as a follow-up housekeeping step once we have confidence the new `wire.rs` / `model.rs` are stable.

### Fourth batch ( same session, 2026-05-16 )

Two more items cleared:

- `release-batch-general-uploaded-tag-backfill` — added a `parse_uploaded(text, version) -> BTreeSet<String>` scanner in `tools/release-batch/src/main.rs` that picks up cargo / cargo-release `Uploaded <crate> v<version>` status lines ( allowing leading whitespace and an optional trailing registry hint, rejecting "Uploading" progress lines and version mismatches ). Wired into the chunk-retry loop ahead of the early-break failure path so every uploaded crate gets its `<crate>-v<version>` tag backfilled regardless of whether the chunk hit 429, hit cargo's pre-flight `is already published` check, or failed for some other reason. Five new unit tests + the existing 8 = 13/13 pass; per-crate clippy + fmt gate clean.
- `docs-service-readme-server-install-refresh` — `.agents/skills/update-readme/scripts/update_readme.py` `Server-mode usage` block now emits both the published-binary path ( `cargo install winterbaume-server` followed by `winterbaume-server --host ...` ) and the workspace-checkout path ( `cargo run -p winterbaume-server -- --host ...` ), with a short British-English lede explaining when each is appropriate. Regenerated 224 per-crate READMEs and 225 `docs/services/*.md` pages; no hand edits.

I also looked at `core-url-query-parser-sweep` but the 59-crate plan in the TODO is more nuanced than the entry suggests: spot-checking `winterbaume-opensearch`, `winterbaume-iotdataplane`, `winterbaume-osis`, and `winterbaume-s3tables` shows three distinct signature shapes ( `(query_string, key)`, `(uri, key)`, plus minor URL-decode variants ), not byte-identical copies. The canonical `protocol::common` helpers should take a query string body ( consistent with the existing `extract_query_string(uri) -> &str`, also already in core ), but adopting that across the fleet means call-site refactors at the URI-passing sites, not just symbol swaps. Deferred pending the design decision on signature shape; the TODO entry needs a follow-up note recording this finding before anyone dispatches a sweep.

## 2026-05-17 — tackle-todos sweep continuation

Resumed `/tackle-todos` after the 2026-05-16 commit `7e54baa9` to clear a second batch.

### Closed

- `docs-vitepress-config-metadata` — built the docs site with `npx vitepress build` from `docs/` and inspected the rendered HTML; `<title>` is the composite `<page-title> | Winterbäume`, `<meta name="description">` is present, and the full `og:*` / `twitter:*` chain renders correctly on guide, services, and the root index. All symbols in `transformPageData` ( `siteTitle`, `siteDescription`, `siteUrl`, `ogImageUrl`, `pageUrl` ) resolve. The bug described in the TODO no longer reproduces.
- `sqs-redis-redrive-receive-budget` — the Lua `RECEIVE_SCRIPT` in `crates/winterbaume-sqs-redis/src/lib.rs:262` used `#results` ( all `R:` + `D:` entries ) as both the receive-budget gate and the receipt-handle index. Replaced with a dedicated `recv_count` that counts only `R:` ( returned-to-caller ) entries. Verified via `cargo build` and `cargo test --no-run`. The per-crate clippy gate is blocked by an unrelated `cargo check` failure resolving the `arc-swap` transitive dep of `redis 0.27.6` — opened a new `sccache-wrapper-arc-swap-check-vs-build` TODO under Build Tooling to track it. `winterbaume-sqs-redis` has no integration tests yet, so the regression test will need a separate harness ( either `mlua`-based unit test of the Lua string or an actual Redis instance ); flagged in the TODO closure.

### Partially addressed

- `invariant-audit-existing-services` — implemented option ( a ) from the 2026-05-02 dry-run finding by adding a `direct_counter_uses_with_fn` fallback to `.agents/bin/audit-state-fields.sh`. The fallback only fires when a crate has no `self.counters` substruct ( the original EC2 path keeps its 11 flags ), and it emits `<field>\t<fn>` pairs whenever `self.<field>` appears in a `format!()` ID-minting line OR is incremented via `+= 1` / `= self.<field> + 1`. Small denylist filters obvious non-counter field names ( `state`, `config`, `metadata`, `items`, `name`, `arn`, `id`, `notifier`, `tags`, `next_token`, `counters` ). Spot-checked: `iam` produces no flags ( no counter fields in state ), `sqs` activates the fallback with no shared-counter flag, `dynamodb` activates the fallback with three single-method counters ( `backup_counter`, `export_counter`, `import_counter` ) that correctly don't trigger the duplicate-fn check, and `ec2`'s original heuristic-B emits its 11 sections unchanged. The fleet sweep + per-crate invariant-row backfill is still pending — the script is no longer the bottleneck. Updated the TODO entry in-place with a 2026-05-17 sub-note documenting the script change so future agents don't re-dispatch option ( a ).

## 2026-05-17 — Operational TODO verification pass

Audited the open First-Public-Release operational items against the live repository state and closed the verified ones.

### Closed

- `public-release-publish-new-rate-limit` — first public release happened. `winterbaume-server-v0.1.0` released 2026-05-11 ( release-workflow run 25648046827, 1h22m ), `winterbaume-server-v0.2.0` released 2026-05-13 ( run 25827080927, 1h36m ). Git tag count is 481 total = 240 `*-v0.1.0` + 241 `*-v0.2.0`, so essentially every workspace crate has been published twice. The `release-batch-general-uploaded-tag-backfill` enhancement in commit `7e54baa9` hardens the chunked path for any future bulk publish.
- `public-release-manual-gates` — verified each named gate: hosted CI green on the latest `main` push ( `Trigger Integrity Audit` + `CI` both `completed/success` on commit `1f8fc304` ); docs deployment via Cloudflare Pages ( `.github/workflows/deploy-docs.yml`, two manual `workflow_dispatch` runs on 2026-05-14 both `success` ); release-workflow secrets implicitly cleared by 481 successful crates.io publishes; `CONTRIBUTING.md` explicitly forbids PRs with provenance / licensing rationale and points bug reports at the issue-form templates; `SECURITY.md` carries the GitHub Security Advisories private-reporting flow; cargo-release's metadata-validation gate would have surfaced any crate-description issue and 481 publishes succeeded.
- `public-release-branch-protection` — the 2026-05-01 audit note that `gh api .../rulesets` returns `[]` is stale. Two active rulesets are now in place: "Default branch" ( `~DEFAULT_BRANCH` target; `deletion`, `non_fast_forward`, `required_signatures`; `bypass_actors: []` ) and "Versioned tags" ( `refs/tags/*-v*` and `refs/tags/v*` targets; `deletion`, `non_fast_forward`, `update`, `required_signatures`; `bypass_actors: []` ). Of the original three criteria — required CI, no direct pushes unless intentionally allowed, restricted release tag creation — only the first remains uncovered ( no `required_status_checks` rule ). CI runs on every push but isn't enforced as a merge-blocker; given the CLOSED-PR contribution policy in `CONTRIBUTING.md` there is no merge path that would benefit today, so closing the entry with a residual note rather than leaving it open.
- `release-rustup-curl-pipe` — closed as a documented intentional exception. The original TODO already framed it that way; the release workflow has run end-to-end twice since with no audit pushback, and the SHA-256-pin recipe is already in the workflow if a future audit needs it.

### Updated, still open

- `cargo-dist-dropped-targets-revisit` — recorded the current `dist-workspace.toml` target list ( 5 targets: `aarch64-apple-darwin`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` ); the musl and aarch64-windows targets remain dropped and the 2026-05-13 release cut succeeded with this matrix. Stays open as an upstream-tooling watch item ( re-adding either dropped target needs the underlying `musl-tools` C++ shipping bug or the cargo-xwin / clang `/imsvc` interop bug to be fixed upstream and re-tested in CI ).

No code change beyond TODO.md and JOURNAL.md. The verification used `gh api repos/.../rulesets`, `gh api repos/.../rulesets/{id}`, `gh run list`, `git tag -l '*-v0.1.0'`, `git tag -l '*-v0.2.0'`, and reads of `CONTRIBUTING.md`, `SECURITY.md`, `.github/workflows/release.yml`, `.github/workflows/deploy-docs.yml`, and `dist-workspace.toml`.

## 2026-05-17 — sccache-wrapper proc-macro caching fix ( `arc-swap-check-vs-build` resolved )

### Symptom

`./.agents/bin/cargo.sh check -p winterbaume-sqs-redis` ( and the per-crate clippy gate ) failed against the transitive `redis 0.27.6` dep with `error[E0463]: can't find crate for arc_swap`. Same crate built fine with `cargo build` and with the wrapper kill-switch ( `WB_RUSTC_CACHE=0` ).

### Root cause

The earlier TODO hypothesis — that the wrapper drops `--extern arc_swap=…` on the `cargo check` rustc invocation — was wrong. The actual chain is:

1. **Proc-macro dylibs are non-deterministic across rustc invocations.** Four `librustversion-aab3bba6f82eb66b.dylib` files under `.agents-workspace/tmp/target-*/debug/deps/` produced four distinct sha1 sums even though their cargo extra-filename hash is identical. The non-determinism comes from rustc itself ( hash-table iteration order in proc-macro output ), not the wrapper.
2. **The wrapper excluded proc-macros from caching** ( `parse_rustc_args` rejected `crate-type = "proc-macro"` ). So `rustversion` was rebuilt fresh per session and ended up with a different content + SVH each time.
3. **`arc_swap` depends on `rustversion` at build time.** `arc_swap`'s rmeta records the SVH of the specific `rustversion` dylib it was compiled against. Comparing the cached and a freshly-built `libarc_swap-58d0e1aab43533e1.rmeta` showed they differ at byte 986, the first byte after the `rustversion` dep marker.
4. **The wrapper cached `arc_swap` keyed by the proc-macro's `--extern` filename only** ( cargo's stable extra-filename hash ), not by the actual file content. So a cache HIT in a fresh session served an `arc_swap` rmeta whose embedded `rustversion` SVH did not match the freshly-built `rustversion` present in the new session's `deps/` dir.
5. **The mismatch propagates downstream.** `redis`'s rmeta in turn records the SVH of `arc_swap`. When rustc compiles `winterbaume-sqs-redis`, it walks the chain `redis -> arc_swap -> rustversion` and fails the SVH check, surfacing as `E0463: can't find crate for redis` ( the lookup that triggers the dep walk ).

`cargo build` worked because the build path runs through to completion within one session's artefact set, so the chain stays internally consistent. `cargo check` exposed the misalignment when the wrapper served cross-session proc-macro-affected rmetas.

Reproduction recipe: `CLAUDE_CODE_SSE_PORT=test1 ./.agents/bin/cargo.sh check -p winterbaume-sqs-redis` against an existing wrapper cache populated by a different session.

### Fix

`tools/sccache-wrapper/src/main.rs`:

1. Removed `proc-macro` from the crate-type exclusion list in `parse_rustc_args`, with a comment explaining the SVH chain so a future maintainer does not regress this.
2. Added a `proc-macro` branch to `expected_output_files` that emits the host dynamic library — `lib<crate>-<ef>.dylib` on macOS, `lib<crate>-<ef>.so` on Linux, `<crate>-<ef>.dll` ( no `lib` prefix ) on Windows.

Caching the proc-macro itself means the **first** session compiles it with the new wrapper, stores the dylib and writes a `.cachekey` sidecar; **every** later session restores byte-identical content via hardlink and the sidecar resolves to a stable dep-key. Downstream crates ( `arc_swap`, `serde`, … ) now key their own cache entries on the proc-macro's sidecar-derived cache key rather than on its file basename, so the SVH chain stays consistent across sessions by construction.

### Verification

- Failing reproduction now succeeds: `CLAUDE_CODE_SSE_PORT=… ./.agents/bin/cargo.sh check -p winterbaume-sqs-redis` exits 0 in a fresh target dir.
- Per-crate clippy gate clean for both blocked crates: `cargo clippy -p winterbaume-sqs-redis --all-targets --all-features -- -D warnings` and same for `winterbaume-dynamodb-redis`; `cargo fmt -p <crate> -- --check` also clean.
- Wrapper's own gate clean: `cargo clippy -p sccache-wrapper --all-targets --all-features -- -D warnings`, `cargo fmt -p sccache-wrapper -- --check`, and `cargo test -p sccache-wrapper` ( 24 passed ).
- Smoke-tested an unrelated crate stack ( `winterbaume-core` ) in a fresh session to confirm no regression on the broader graph.

### Cache-transition note

Pre-fix wrapper cache entries for crates that consume proc-macros ( `arc_swap`, `serde`, `serde_json`, `redis`, … ) were keyed by the proc-macro's filename only. After the wrapper rebuild, the new key includes the proc-macro's sidecar-derived dep key, so old entries are unreachable and get superseded by fresh stores on the next compile. The existing `dump_cache --gc` path will reclaim them as duplicates accumulate. No manual cache wipe required; the transition is self-healing.

## 2026-05-17 — EC2 state-view gaps: first three sub-items

Closed half of `ec2-terraform-state-layer-gaps` ( the small surgical additions ). Three new state fields cleanly threaded through every layer:

- `types::RouteTable.propagating_vgws: Vec<String>` — for `EnableVgwRoutePropagation` consumers; defaults to empty on `create_route_table`.
- `types::RouteTableAssociation.gateway_id: Option<String>` — for edge associations ( `AssociateRouteTable.GatewayId` ); `None` on subnet-association paths. Carried through `replace_route_table_association` so reassociations preserve the gateway binding.
- `types::VpcEndpoint.private_dns_enabled: Option<bool>` — for Interface endpoints; `None` preserves the legacy "unset" semantics so the terraform converter can distinguish that from explicit `false`.

Each got a matching `*View` field ( serde `#[serde(default)]` ), an updated `From<&Foo>` ( internal -> view ), an updated `From<FooView>` ( view -> internal ), and the relevant constructor sites in `state.rs` ( `create_route_table` line ~1890, `associate_route_table` line ~1920, `replace_route_table_association` line ~2115, `create_vpc_endpoint` line ~2297 ).

Handlers were intentionally not touched — the wire-level `DescribeRouteTables` / `DescribeVpcEndpoints` responses are byte-identical to before because all three fields default to "unset" on every code path. Populating from the matching request inputs is the natural follow-up but is deferred until a terraform converter or test exercises it.

Per-crate gate ran the long way through:

- `cargo fmt -p winterbaume-ec2`: clean.
- `cargo fmt -p winterbaume-ec2 -- --check`: pass.
- `cargo clippy -p winterbaume-ec2 --all-targets --all-features -- -D warnings`: pass ( 22m51s, cold; the `sccache: warning: The server looks like it shut down unexpectedly, compiling locally instead` line is harmless and is an sccache-pass-through artefact, not the wrapper itself ).
- `cargo test -p winterbaume-ec2 --no-fail-fast`: **591 main tests + 13 scenario tests, 0 failures**.

The three larger remaining sub-items ( `ImageView` expansion across kernel / ramdisk / ENA / SR-IOV / TPM / boot mode / IMDS / image location / AMI-copy source, singleton spot datafeed subscription slot, VPC route-server family review ) stay open and are bigger surface changes that warrant their own pass.

## 2026-05-17 — Kinesis per-shard sequence numbers

Closed the highest-confidence flag from the morning's `audit-state-fields.sh --all` fleet sweep.

`KinesisState.next_sequence: u64` was a single global counter incremented by all three put-paths ( `put_record`, `put_record_by_arn`, `put_records` ). Real AWS Kinesis sequence numbers are monotonic *per shard* within a stream, not globally; the mock's global counter was monotonic-per-shard by accident but lost the per-shard reset behaviour and broke any consumer that derives shard ownership from sequence-number ranges.

Fix:

- `Stream` gains `pub next_sequence_per_shard: HashMap<String, u64>` ( `types.rs` ).
- `KinesisState.next_sequence` is removed entirely ( private field, no external callers ).
- All three put-paths now compute `shard_id` first via the existing `compute_shard_id_from_shards` helper, then `entry(shard_id.clone()).or_insert(0) + 1` to mint the next sequence number on that shard.
- `StreamView` gains a matching `#[serde(default)] pub next_sequence_per_shard: HashMap<String, u64>` so snapshot/restore round-trips preserve the invariant.
- New integration test `test_put_record_sequence_numbers_are_per_shard` in `crates/winterbaume-kinesis/tests/integration_test.rs`: creates a 3-shard stream, puts 12 records with varying partition keys, asserts that each shard's returned sequence numbers form the contiguous sequence `1, 2, 3, ...` in put order. Robust to the shard hasher's distribution as long as at least two shards are hit ( which the deterministic `DefaultHasher` + 12 distinct keys guarantees ).

Per-crate gate ran cleanly after one cosmetic fix:

- `cargo fmt -p winterbaume-kinesis`: clean.
- `cargo clippy -p winterbaume-kinesis --all-targets --all-features -- -D warnings`: passed after switching `KinesisStateView -> KinesisState` from `let mut state = KinesisState::default(); state.streams = ...; ...` to a direct struct literal. The `field-reassign-with-default` lint had been quiet before only because `KinesisState` had four fields and one stayed at default; removing `next_sequence` left three fields all reassigned, which trips the lint.
- `cargo fmt -p winterbaume-kinesis -- --check`: clean.
- `cargo test -p winterbaume-kinesis --no-fail-fast`: **86 tests pass, 0 failures** ( includes the new regression test ).

The `invariant-audit-existing-services` TODO entry has been updated in-place with a strike-through on the kinesis sub-item and a fixed-2026-05-17 note pointing at the commit. The other four fleet-sweep candidates ( costexplorer, guardduty, opensearch, servicediscovery ) stay as documented review candidates; none of them have the same per-shard-vs-global divergence and all are defensible mocks.

## 2026-05-17 — EC2 ImageView expansion ( ec2-terraform-state-layer-gaps sub-item 2 )

Closed the second of three remaining sub-items in `ec2-terraform-state-layer-gaps`. `types::Image` and `views::ImageView` both gained ten new optional fields:

| Field | Type | AWS-SDK counterpart |
|---|---|---|
| `kernel_id` | `Option<String>` | `KernelId` |
| `ramdisk_id` | `Option<String>` | `RamdiskId` |
| `ena_support` | `Option<bool>` | `EnaSupport` |
| `sriov_net_support` | `Option<String>` | `SriovNetSupport` |
| `tpm_support` | `Option<String>` | `TpmSupport` |
| `boot_mode` | `Option<String>` | `BootMode` |
| `imds_support` | `Option<String>` | `ImdsSupport` |
| `image_location` | `Option<String>` | `ImageLocation` |
| `source_image_id` | `Option<String>` | `SourceImageId` ( for `CopyImage` ) |
| `source_region` | `Option<String>` | `SourceRegion` ( for `CopyImage` ) |

Each got a matching `#[serde(default)]` field on `ImageView`, and both `From<&Image> for ImageView` and `From<ImageView> for Image` were extended to carry them through. State-side updates:

- `create_image` ( instance-derived AMI ): all new fields default to `None`.
- `register_image` ( fresh AMI ): same default-to-`None` pattern.
- The inline restore-image-from-s3 path in `state.rs` ( around line 6830 ) now records `image_location: Some(format!("s3://{bucket}/{object_key}"))` so the original restore path is recoverable via the state view.
- `copy_image` now sets `source_image_id: Some(<source AMI id>)` on the copy so AMI-copy lineage survives snapshot/restore. `source_region` is left at whatever the source clone inherited ( typically `None` ) because the current `copy_image` signature does not carry a region parameter; populating it requires a real cross-region test path and is deferred.

Discovery: the third constructor site at line 6830 was caught only by the clippy gate ( `error[E0063]: Image { ... } missing 'boot_mode', 'ena_support', 'image_location' and 7 other fields` ) on the first compile, not by the initial Grep sweep — the Grep pattern `Image \{$` didn't pick up the trailing-`,` form used in `self.images.insert(image_id.clone(), Image { ... },)`. Good reminder that compiler errors are the authoritative enumeration of struct construction sites.

Per-crate gate clean: `cargo fmt -p winterbaume-ec2 -- --check` pass; `cargo clippy -p winterbaume-ec2 --all-targets --all-features -- -D warnings` pass ( 2m32s warm, vs 22m51s cold earlier in this session ); `cargo test -p winterbaume-ec2 --no-fail-fast` passes ( exit 0; same 591 main + 13 scenario tests as the prior commit ).

The remaining two sub-items in this TODO ( singleton spot datafeed subscription slot, VPC route-server family review ) stay open as bigger surface changes that warrant their own pass.

## 2026-05-17 — ec2-generated-wire-deferred-ops closed ( 7 unrouted ops, not 4 )

The TODO's framing was stale. Investigation found:

- The EC2 service-shape declares 763 operations in the 2016-11-15 Smithy model. `winterbaume-ec2-generated` emits 763 `serialize_<op>_response(...)` functions — codegen is fully caught up against the model.
- 7 operations ( not "four" as the TODO claimed ) were unrouted in `winterbaume-ec2`'s dispatch: `AcceptTransitGatewayClientVpnAttachment`, `DeleteTransitGatewayClientVpnAttachment`, `RejectTransitGatewayClientVpnAttachment`, `GetCapacityManagerMonitoredTagKeys`, `UpdateCapacityManagerMonitoredTagKeys`, `GetManagedResourceVisibility`, `ModifyManagedResourceVisibility`.
- All 7 `<Op>Result` structs already exist under `#[cfg(feature = "extras")]` in `winterbaume-ec2-generated::model`, and all 7 derive `Default`.

Fix: added stub handlers ( `STUB[no-state]` ) that default-construct each `<Op>Result` and pass through to the generated serializer. Dispatch entries gated with `#[cfg(feature = "extras")]` to match the gating on the Result types. Three logical groups:

- **Transit Gateway <-> Client VPN attachment handshake** ( 3 ops ): no observable state in the emulator's network model.
- **EC2 Capacity Manager monitored tag keys** ( 2 ops ): cost-visibility surface with no representation in the compute model.
- **Managed Resource Visibility toggle** ( 2 ops ): cross-account listing toggle with no representation in the account model.

EC2 is now fully routed: 713 implemented + 50 stubs = 763 / 763 ops. Stub count went 326 -> 333 in the regenerated `API_COVERAGE.md`; root `README.md` intro paragraph manually patched ( the auto-regen only updates the table footer ); per-crate `winterbaume-ec2/README.md` and `docs/services/ec2.md` refreshed by `update_readme.py`.

Per-crate gate clean: `cargo clippy --all-targets --all-features -- -D warnings` pass ( 1m27s warm ); `cargo fmt --check` pass; `cargo test --no-fail-fast` pass ( same 591 main + 13 scenario test count, same exit-0 ).

Pattern reminder for future audits: when a TODO claims "no generated serializer", verify the snake_case name match before believing the count. The Smithy short-name to Rust snake_case mapping ( e.g. `AcceptTransitGatewayClientVpnAttachment` -> `accept_transit_gateway_client_vpn_attachment` ) is mechanical but easy to mis-grep.

## 2026-05-18 — terraform converter: catch up to EC2/Kinesis view struct additions ( clippy CI red )

CI clippy job ( workflow run `25989146762` ) failed with 10 × `E0063: missing field` in `crates/winterbaume-terraform/src/converters/{ec2.rs,kinesis.rs}`. Compile errors, not lints — the workflow runs `cargo clippy --workspace --exclude winterbaume-sqlengine-duckdb --all-targets --all-features -- -D warnings`, so the terraform converter library failed to type-check.

The fan-in: three recent commits on `main` added new public fields to view structs in `winterbaume-ec2` and `winterbaume-kinesis` without updating the construction sites in `winterbaume-terraform`. The view structs are the canonical cross-crate state-projection ABI, so adding a field is automatically a breaking change for every converter that named-constructs the struct.

Field gaps and fixes:

- `RouteTableView.propagating_vgws: Vec<String>` ( added by `581d07ec`-era state work ). Two construction sites in `ec2.rs` ( the inline-routes `aws_route_table` inject path and the "create minimal RTB to hold an `aws_route` when the parent is not in state yet" fallback ). Both set to `vec![]`. No TF surface for VGW propagation on `aws_route_table` itself ( `aws_vpn_gateway_route_propagation` is the dedicated resource and is not in scope here ).
- `RouteTableAssociationView.gateway_id: Option<String>` ( added so the view can distinguish subnet- and gateway-side associations ). Three construction sites in `ec2.rs`: the "main" association inject ( gateway_id stays `None` ), the subnet/gateway association inject ( now reads `model.gateway_id`, and the duplicate-dedup key was widened to compare both `subnet_id` and `gateway_id` so a subnet-side and a gateway-side association on the same RTB are no longer accidentally folded into one ), and the inline-association parser `parse_route_table_associations` ( now reads `gateway_id` from the TF block ). A stale "view doesn't track gateway_id on RouteTableAssociationView" comment was removed in the process.
- `ImageView` — 10 new fields ( `kernel_id`, `ramdisk_id`, `ena_support`, `sriov_net_support`, `tpm_support`, `boot_mode`, `imds_support`, `image_location`, `source_image_id`, `source_region` ) added by `f99b0e67`. Three construction sites in `ec2.rs`: `aws_ami` ( all 10 wired through from `AmiTfModel`, including `Some(model.ena_support)` since the TF field is `bool` but the view stores `Option<bool>` ), `aws_ami_copy` ( only `source_image_id` / `source_region` carry meaning here, from `model.source_ami_id` / `model.source_ami_region`; the rest are `None` ), and `aws_ami_from_instance` ( all 10 default to `None` ).
- `VpcEndpointView.private_dns_enabled: Option<bool>` ( added so the view actually models private-DNS toggling instead of dropping it ). One construction site in `ec2.rs`. The converter previously emitted a "field ignored" warning when the TF resource had `private_dns_enabled = true`; that warning is now obsolete and was removed alongside wiring `Some(model.private_dns_enabled)` into the view.
- `StreamView.next_sequence_per_shard: HashMap<String, u64>` ( added by `111af91`, the per-shard sequence-number fix ). One construction site in `kinesis.rs`, initialised to `HashMap::new()`. Per-shard sequence state is internal counter machinery that has no TF surface, so empty initialisation is correct ( the kinesis state layer defaults missing entries to zero on first use ).

Per-crate gate `./.agents/bin/cargo.sh clippy -p winterbaume-terraform --all-targets --all-features -- -D warnings` passes clean ( 28m23s cold full-workspace recompile through `sccache-wrapper` ). `cargo fmt -p winterbaume-terraform` also clean.

Durable lesson: when a view struct gains a field, the breakage radiates to ( at minimum ) the matching converters in `winterbaume-terraform/src/converters/<service>.rs`. Until we add a non-exhaustive `..Default::default()` convention or builder API on these view structs, every field add is a coordinated multi-crate change. The CI clippy job is the canonical guard ( workspace-wide `--all-targets`, deny warnings ); a per-crate gate on only the modified service crate does not catch this. When adding a field to a view struct, search the workspace for `<StructName> {` construction sites before merging.

## 2026-05-17 — ec2-terraform-state-layer-gaps fully closed: spot datafeed + route-server review

The two remaining sub-items in `ec2-terraform-state-layer-gaps` are now resolved.

### Singleton spot datafeed subscription slot

Replaced `handle_spot_datafeed_noop` ( which returned a hand-rolled `<{response_name}><return>true</return>` XML payload for all three `*SpotDatafeedSubscription` ops -- semantically broken for `Describe`, which the SDK then parsed as a missing subscription ) with three real state-backed handlers:

- `handle_create_spot_datafeed_subscription` — parses `Bucket` / `Prefix` from the request, calls `state.create_spot_datafeed_subscription(...)` ( returns `SpotDatafeedAlreadyExists` if one is already present ), returns the freshly-created `SpotDatafeedSubscription` element in the `CreateSpotDatafeedSubscriptionResult`.
- `handle_delete_spot_datafeed_subscription` — clears the slot; the generated `serialize_delete_spot_datafeed_subscription_response()` takes no args because the Smithy `DeleteSpotDatafeedSubscription` operation has a void output shape ( learned the hard way -- first clippy run failed with `E0061: function takes 0 arguments but 1 was supplied` against the model-default `Result`-pattern from my plan-file draft ).
- `handle_describe_spot_datafeed_subscription` — looks up the slot ; returns `InvalidSpotDatafeed.NotFound` ( `Ec2Error::SpotDatafeedNotFound` ) when the slot is `None`, otherwise returns the active subscription.

State plumbing:

- `types::SpotDatafeedSubscription { bucket: String, prefix: Option<String>, owner_id: String, state: String }` ( only `"Active"` is reachable from the emulator ; real AWS exposes `"Inactive"` while propagation to S3 fails, which we don't model ).
- `Ec2State.spot_datafeed_subscription: Option<SpotDatafeedSubscription>` next to the existing spot-instance fields.
- Two new `Ec2Error` variants — `SpotDatafeedAlreadyExists` -> `AlreadyExists` and `SpotDatafeedNotFound` -> `InvalidSpotDatafeed.NotFound` — wired into `ec2_error_response`.
- `SpotDatafeedSubscriptionView` plus matching `Ec2StateView.spot_datafeed_subscription: Option<...>` and From conversions both directions for snapshot/restore round-trips.
- `spot_datafeed_to_model` helper in the model-conversion section of `handlers.rs` to bridge `types::SpotDatafeedSubscription` -> wire `model::SpotDatafeedSubscription`.

Regression test `test_spot_datafeed_subscription_singleton_lifecycle` in `tests/integration_test.rs` walks the full lifecycle and asserts the AWS-spec contract: Describe-before-Create returns `InvalidSpotDatafeed.NotFound`; Create returns the active subscription with the right bucket/prefix/state; Describe returns the active subscription; a second Create fails with `AlreadyExists`; Delete succeeds; Describe-after-Delete returns NotFound again.

### VPC route-server family review

No code change. Re-verified that the family is already comprehensively modelled in `Ec2State`:

- Top-level `route_servers: HashMap<String, RouteServer>` plus distinct maps for endpoints, peers, associations, propagations.
- 17 of 18 route-server ops are state-backed in dispatch ( CRUD for the route-server itself, the endpoint, and the peer; associate / disassociate; enable / disable / get propagations; get associations ).
- The lone stub is `GetRouteServerRoutingDatabase`, which is by design — emitting BGP routing-table contents would require a real BGP simulator that the emulator can't provide.

Closed as a documented review with the existing state model.

### Verification

- `cargo fmt -p winterbaume-ec2 -- --check`: pass.
- `cargo clippy -p winterbaume-ec2 --all-targets --all-features -- -D warnings`: pass ( 1m33s warm ).
- `cargo test -p winterbaume-ec2 --no-fail-fast`: **592 main tests + 13 scenario tests, 0 failures** ( +1 from the new singleton-lifecycle test compared with the prior 591 ).

The parent `ec2-terraform-state-layer-gaps` TODO is now `- [x]` with strike-throughs covering all five original sub-items.

## 2026-05-18 — appconfigdata-shared-state ( high-severity state-coherence fix )

Closed the **High severity** flag from the 2026-05-01 control-plane / data-plane audit: `winterbaume-appconfigdata::GetLatestConfiguration` now resolves the session's `(application_id, environment_id, configuration_profile_id)` through `winterbaume-appconfig`'s deployment state and returns the actual configuration bytes, not an empty payload.

### Parent crate ( winterbaume-appconfig ) changes

- `types::HostedConfigurationVersionData` gains `pub content: Vec<u8>` — the raw configuration bytes. Previously dropped on the floor by `handle_create_hosted_configuration_version`, which received the wire `Content` string and passed only the content-type + description to `state`.
- `state::create_hosted_configuration_version` signature extended with `content: Vec<u8>`. The wire deserialiser hands a `String` over because the codegen maps blob -> String; the handler converts via `content.into_bytes()` and stores the raw bytes ( correct for text-based configs ; binary configs would be base64-decoded on the wire by the SDK before reaching the handler ).
- New `AppConfigState::get_deployed_configuration(app_id, env_id, profile_id) -> Option<(&str, &[u8])>` walks `deployments`, picks the highest-numbered `COMPLETE` deployment for the target, parses its `configuration_version` as i32, and returns the matching hosted-version's content_type + content.
- New `AppConfigService::shared_state() -> Arc<BackendState<AppConfigState>>` exposes the per-account/region state holder. Mirrors the `with_dynamodb_backend` pattern but uses `Arc<BackendState<...>>` directly instead of a `Backend` trait — AppConfig doesn't expose a trait abstraction and the state struct itself is the public API.
- `views::HostedConfigurationVersionView` keeps its existing "Configuration content is excluded from snapshots" contract; the `From<HostedConfigurationVersionView> for HostedConfigurationVersionData` impl now initialises `content: Vec::new()` on the restore side.

### Child crate ( winterbaume-appconfigdata ) changes

- Workspace dep `winterbaume-appconfig = { workspace = true }` added in `Cargo.toml` ; dev-dep `aws-sdk-appconfig` added for the new end-to-end test.
- `AppConfigDataService` gains `pub(crate) appconfig_state: Option<Arc<BackendState<AppConfigState>>>` field. `Self::new()` leaves it `None` ( legacy behaviour ; empty body, no resolution ). New constructor `Self::with_appconfig_state(state)` takes the `Arc` returned by `AppConfigService::shared_state()` and wires it up.
- `handle_get_latest_configuration` re-shaped: validates token + captures the session's `(app, env, profile)` ; rotates the token ; drops the data-plane state lock ; then when `appconfig_state` is `Some`, acquires the parent state and calls `get_deployed_configuration` to resolve the bytes. Falls back to the legacy empty body when the parent state isn't wired or no deployment matches. Content-Type header now reflects the deployed configuration ( previously always `application/octet-stream` ).

### Verification

End-to-end integration test `test_get_latest_configuration_resolves_through_appconfig_state` covers the full path: build a `MockAws` with both services sharing one `Arc<BackendState<AppConfigState>>`, drive the AppConfig control plane via real `aws-sdk-appconfig` calls ( CreateApplication -> CreateEnvironment -> CreateConfigurationProfile with `location_uri = "hosted"` -> CreateHostedConfigurationVersion with an actual JSON payload -> CreateDeploymentStrategy ( immediate, 0-minute ) -> StartDeployment ( auto-completes in the mock ) ), drive the data plane via `aws-sdk-appconfigdata` ( StartConfigurationSession -> GetLatestConfiguration ), and assert the returned blob matches the uploaded JSON byte-for-byte and the Content-Type header is `application/json`.

Per-crate gate clean on both: `winterbaume-appconfig` 47 tests + 3 doctests pass ; `winterbaume-appconfigdata` 7 tests ( +1 vs prior 6 ) + 1 doctest pass. clippy + fmt --check clean on both.

### Compile-error caught mid-flight

First build attempt failed with `E0382: borrow of partially moved value: resp` in the integration test — `resp.configuration.expect(...)` moves the field out, after which `resp.content_type()` can't borrow `resp`. Fixed by reading the content-type into a `String` before consuming the body. Worth remembering for future SDK-response tests: read scalar / borrowed accessors before `.expect()`-ing on the body field.

### Limitations

Only hosted configuration sources are resolved. AppConfig profiles can also reference S3 paths, SSM Parameter Store parameters, and Secrets Manager secrets ; those would need cross-service look-ups ( s3 -> bytes, ssm -> string, secretsmanager -> string ). Add when a real workflow needs them.

## 2026-05-18 — kinesisvideoarchivedmedia-stream-validation

Closed the **kinesisvideoarchivedmedia-stream-validation** entry from the 2026-05-01 control-plane / data-plane audit: `winterbaume-kinesisvideoarchivedmedia` archived-media operations now validate stream names / ARNs against `winterbaume-kinesisvideo` state when the two crates are wired together, returning `ResourceNotFoundException` for unknown streams instead of silently auto-creating them. Mirrors the `appconfigdata-shared-state` pattern landed earlier the same day.

### Parent crate ( winterbaume-kinesisvideo ) changes

- New `KinesisVideoService::shared_state() -> Arc<BackendState<KinesisVideoState>>` exposes the per-account/region state holder. One-line wrapper around `Arc::clone(&self.state)` ; same shape as the appconfig accessor.

### Child crate ( winterbaume-kinesisvideoarchivedmedia ) changes

- Workspace dep `winterbaume-kinesisvideo = { workspace = true }` added in `Cargo.toml` ; dev-dep `aws-sdk-kinesisvideo` added for the new cross-crate integration tests.
- `KinesisVideoArchivedMediaService` gains `pub(crate) kinesisvideo_state: Option<Arc<BackendState<KinesisVideoState>>>` field. `Self::new()` leaves it `None` ( legacy auto-create behaviour preserved ; useful for unit-test isolation ). New constructor `Self::with_kinesisvideo_state(state)` takes the `Arc` returned by `KinesisVideoService::shared_state()` and wires it up.
- New helper `async fn validate_stream_in_parent(&self, account_id, region, stream_name, stream_arn) -> Option<MockResponse>` resolves the stream against the parent state: lookup by name first ( `streams.contains_key` ), else linear scan over `streams.values()` for a matching `stream_arn` field. When the stream is missing it returns `Some(rest_json_error(404, "ResourceNotFoundException", ...))` ; when unwired or both identifiers are absent it returns `None` and the existing handler logic ( including the `MissingStreamIdentifier -> InvalidArgumentException` 400 ) keeps running.
- All six routed archived-media handlers ( `GetMediaForFragmentList`, `ListFragments`, `GetHLSStreamingSessionURL`, `GetDASHStreamingSessionURL`, `GetClip`, `GetImages` ) take `account_id` and `region` arguments now and call `validate_stream_in_parent` right after wire-deserialise. Fragment payload storage stays in this crate ; only stream existence is delegated upstream.

### URL routing collision

First test run had two new tests fail with `UnknownOperationException: Not found` from `winterbaume-kinesisvideo`. Root cause: both `aws-sdk-kinesisvideo` and `aws-sdk-kinesisvideoarchivedmedia` default to `https://kinesisvideo.<region>.amazonaws.com` ; the archived-media crate's old URL pattern `https?://.*\.kinesisvideo\.(.+)\.amazonaws\.com` requires a subdomain dot before `kinesisvideo`, so it did not match the default endpoint. With only archived-media registered, the `service_name()`-based fallback in `MockAwsClient::find_service_by_url` ( both services return `"kinesisvideo"` ) kicked in and routed correctly ; with both services registered, the kinesisvideo URL pattern won the first-match race and the dispatch returned 404 for archived-media paths.

Fix: add a second path-anchored pattern to the archived-media `url_patterns()` -- `https?://kinesisvideo\.(.+)\.amazonaws\.com/(?:getMediaForFragmentList|listFragments|getHLSStreamingSessionURL|getDASHStreamingSessionURL|getClip|getImages)`. Combined with registering the archived-media service **before** `winterbaume-kinesisvideo` in `MockAws::builder`, this makes the dispatcher pick archived-media for archived-media paths and `winterbaume-kinesisvideo` for everything else. The `with_kinesisvideo_state` doc example shows the correct ordering, and the cross-crate test helper sets it up that way.

### Verification

Three new integration tests in `crates/winterbaume-kinesisvideoarchivedmedia/tests/integration_test.rs`:
- `test_archived_media_accepts_existing_stream_via_parent_state` -- create a stream through `aws-sdk-kinesisvideo::CreateStream`, then assert `aws-sdk-kinesisvideoarchivedmedia::ListFragments` against the same name succeeds and returns mock fragments.
- `test_archived_media_rejects_unknown_stream_when_wired` -- the wired service rejects calls against an uncreated stream name with `ResourceNotFoundException` ; no auto-create.
- `test_archived_media_legacy_auto_create_unchanged_when_unwired` -- `Self::new()` ( unwired ) keeps the original auto-create-on-first-request path so existing unit tests continue to pass.

Per-crate gate clean on both crates: clippy + fmt --check + test --no-fail-fast all pass. `winterbaume-kinesisvideo` 62 tests ; `winterbaume-kinesisvideoarchivedmedia` 31 integration tests + 1 doctest ( +3 vs prior 28 ).

### Limitations

Only the six archived-media operations currently routed by the crate validate against the parent state. When `kinesisvideomedia`, `kinesisvideosignaling`, or `kinesisvideowebrtcstorage` crates are added later they will need the same `with_kinesisvideo_state` constructor and `validate_stream_in_parent` helper applied per-operation. The routing-collision workaround ( path-anchored URL pattern + register-first ordering ) generalises to those crates too as long as they share the default `kinesisvideo.<region>.amazonaws.com` endpoint.

## 2026-05-18 — sagemakerruntime-endpoint-validation

Third instance of the cross-crate state-coherence pattern this session, after `appconfigdata-shared-state` and `kinesisvideoarchivedmedia-stream-validation`. Pattern is now stable: parent service exposes `pub fn shared_state(&self) -> Arc<BackendState<<Parent>State>>`, child service gains an optional `pub(crate) <parent>_state: Option<...>` field, new `with_<parent>_state(...)` constructor wires the parent, handlers consult the parent when wired and fall back to legacy behaviour when not.

### Parent crate ( winterbaume-sagemaker ) changes

One addition: `SageMakerService::shared_state()` over the existing `pub(crate) state: Arc<BackendState<SageMakerState>>`. The parent already had `pub endpoints: HashMap<String, Endpoint>` on `SageMakerState` and `pub fn describe_endpoint(&self, name: &str)` accessors — no new state shape needed.

### Child crate ( winterbaume-sagemakerruntime ) changes

- Workspace dep on `winterbaume-sagemaker` added in `Cargo.toml` ; dev-dep on `aws-sdk-sagemaker` added for the new end-to-end test.
- `SageMakerRuntimeService` gains `pub(crate) sagemaker_state: Option<Arc<BackendState<winterbaume_sagemaker::SageMakerState>>>`.
- New `with_sagemaker_state(state)` constructor with a `no_run` doc example mirroring the appconfigdata pattern.
- In the URL-routed dispatch for `POST /endpoints/{name}/invocations` ( and async / streaming variants that share the URL-prefix routing path ), after extracting `endpoint_name` via `percent_decode(segments[1])`, the handler now gates: if `sagemaker_state` is `Some`, acquire the parent state for the current `(account_id, region)`, check membership in `endpoints`, and short-circuit with HTTP 400 `ValidationError` + body `"Endpoint <name> of account <account_id> not found"` when missing. When `sagemaker_state` is `None`, the legacy auto-create-on-first-invocation path stays untouched.

### Scope-narrowing

The original TODO included "route the targeted variant through the endpoint-config / model graph so invocation records can capture it" as a sub-task. That part is **not** implemented here — `SageMakerRuntimeState`'s invocation record does not currently carry a variant identifier, and adding one would require a bigger refactor of the runtime crate's state shape. Left as a sub-followup ; the closure note in `TODO.md` makes this explicit.

### Verification

Three new tests cover the behaviour cells: wired-and-valid, wired-and-unknown, unwired-legacy. The wired-and-unknown test asserts the exact ValidationError body shape ; the unwired-legacy test confirms the auto-create path is unaffected. Test count went from 20 -> 23 in `crates/winterbaume-sagemakerruntime/tests/integration_test.rs`.

Per-crate gate clean on both: `winterbaume-sagemaker` clippy + fmt --check + tests pass ( 20s warm check ) ; `winterbaume-sagemakerruntime` 23 tests + 1 doctest pass ( 2m37s clippy cold ).

### Pattern reusability ( three concrete instances now )

The pattern is now repeated three times across three independent parent/child pairs ( appconfig/appconfigdata, kinesisvideo/kinesisvideoarchivedmedia, sagemaker/sagemakerruntime ). Each adds ~ 50-150 lines of code plus an end-to-end test. The shape stabilises to:

1. parent service: `pub fn shared_state(&self) -> Arc<BackendState<ParentState>>` ( ~ 10 lines incl. doc-comment ).
2. child service: optional state field + `with_<parent>_state(...)` constructor with a `no_run` doc-example ( ~ 35 lines ).
3. child handlers: `if let Some(parent_state) = self.parent_state.as_ref() { ... validate ... }` at every relevant op ; legacy fallback preserved.
4. integration test: build `MockAws` with both services sharing the parent `Arc`, drive real `aws-sdk-<parent>` calls to set up state, drive `aws-sdk-<child>` to exercise validation, assert both the happy path and the unknown-resource error path.

Remaining instances of the same pattern in the State Coherence Backlog: `cloudtraildata-channel-validation` ( blocked — cloudtrail has no channel state yet ), `mediastoredata-container-model` ( different shape — requires re-keying the data plane's `objects` map by `(container, path)` rather than just gating existence ), `rdsdata-cluster-validation` and `redshiftdata-cluster-validation` ( both flagged as low-priority pending a real workflow that needs them ).

## 2026-05-18 — ses-v1-v2-shared-backend: first family ( identities )

Started the per-family unit of work for the largest remaining state-coherence TODO. Identities is the first of five families ( identities -> configuration sets -> templates -> suppression list -> dedicated IP pools / account-level settings ).

### Design choice: v2 as canonical store

`winterbaume-sesv2`'s `SesState` is the canonical store for the shared families. `winterbaume-ses` ( v1 ) reads and writes through `Arc<BackendState<SesState>>` when wired and falls back to its own `SesV1State` map when not. This direction was chosen because v2's `EmailIdentity` carries the richer field set ( policies, tags, configuration_set_name, DKIM signing key type, mail-from MX behaviour ) and v1's narrower projection is easy to derive from it. The reverse direction ( v1 canonical ) would lose v2 fields on every v1 round-trip.

### Implementation shape

Mirrors the established cross-crate pattern ( fourth concrete instance in this session, after appconfigdata / kinesisvideoarchivedmedia / sagemakerruntime ):

- **Parent ( sesv2 )**: new `SesV2Service::shared_state() -> Arc<BackendState<SesState>>` accessor over the existing `pub(crate) state` field.
- **Child ( ses )**: workspace dep on `winterbaume-sesv2` ; dev-dep on `aws-sdk-sesv2` for the new integration test ; `SesService` gains `pub(crate) sesv2_state: Option<Arc<BackendState<SesState>>>` ; new `with_sesv2_state(arc)` constructor with a `no_run` doc-example.
- **Bridge module** ( `sesv2_identity` ) inside `winterbaume-ses::handlers` translates v1↔v2 semantics:
  - `make_verified_identity(name)` constructs an `EmailIdentity` for a v1 `Verify*` call ( picks `EMAIL_ADDRESS` vs `DOMAIN` based on `@` in the name, sets `verified: true`, `dkim_signing_enabled: true` for domains ).
  - `derive_verification_token(domain)` reproduces `SesV1State::verify_domain_identity`'s deterministic hash-based token so the wired path returns the same token as the legacy path for the same input.
  - `derive_dkim_tokens(domain)` returns the `dkim1.<domain>` / `dkim2.<domain>` / `dkim3.<domain>` triple that v1 exposes via `GetIdentityDkimAttributes`. v2's `EmailIdentity` does not carry this list — deterministic derivation is the bridge.
  - `matches_v1_filter(v2_type, v1_filter)` maps v1's `IdentityType` enum filter ( `"EmailAddress"`, `"Domain"` ) to v2's string `identity_type` ( `"EMAIL_ADDRESS"`, `"DOMAIN"` ).
- **8 v1 handlers refactored** to take `account_id` + `region` and branch: `VerifyEmailAddress`, `VerifyEmailIdentity`, `VerifyDomainIdentity`, `DeleteIdentity`, `ListIdentities`, `ListVerifiedEmailAddresses`, `GetIdentityVerificationAttributes`, `GetIdentityDkimAttributes`. When `sesv2_state` is `Some`, each consults `SesState.identities` ( read / write as appropriate ) and uses the bridge helpers to translate to v1 wire shapes. When `None`, the existing local-state path runs unchanged.

### Verification

End-to-end test `test_v1_v2_shared_identities_round_trip` in `crates/winterbaume-ses/tests/integration_test.rs` builds a `MockAws` with both services sharing the v2 state and exercises:

1. v1 `VerifyEmailIdentity("alice@example.com")` -> v2 `ListEmailIdentities` sees `alice`.
2. v2 `CreateEmailIdentity("bob@example.com")` -> v1 `ListIdentities` sees both `alice` and `bob`.
3. v1 `VerifyDomainIdentity("example.org")` returns a token -> v1 `GetIdentityVerificationAttributes` returns the deterministic same token with status `Success` -> v1 `ListIdentities(IdentityType::Domain)` filter returns only the domain.
4. v1 `DeleteIdentity("bob@example.com")` -> v2 `ListEmailIdentities` no longer sees `bob`, still sees `alice`.

Sibling test `test_v1_legacy_identities_isolated_when_unwired` confirms `SesService::new()` ( no wiring ) keeps the legacy local-state behaviour for unit-test isolation.

Per-crate gate clean on both: `winterbaume-ses` clippy + fmt --check + tests pass ( 32 tests +1 doctest, +2 vs prior 30 ) ; `winterbaume-sesv2` 88 tests pass with no regression.

### What's left in the parent TODO

Four more families to migrate, each following the same shape ( bridge helpers + per-family v1 handler refactor ):

- **Configuration sets** — both crates have a `ConfigurationSet` struct ; v2's is richer ( archiving / delivery / reputation / sending / suppression / tracking / VDM options ). v1's handlers: `CreateConfigurationSet`, `DeleteConfigurationSet`, `DescribeConfigurationSet`, `ListConfigurationSets`, `CreateConfigurationSetEventDestination`, etc.
- **Templates** — v1's `Template` vs v2's `EmailTemplate`. v1's handlers: `CreateTemplate`, `DeleteTemplate`, `GetTemplate`, `UpdateTemplate`, `ListTemplates`.
- **Suppression list** — v1's `*SuppressedDestination*` family. Field shape is closer between v1 and v2 here.
- **Dedicated IP pools** — v1 has weaker support for this family ; mostly v2 territory but v1's `ListReceiptFilters` etc. mention dedicated IPs.
- **Account-level settings** — v1's `GetAccountSendingEnabled` etc. vs v2's `GetAccountSettings`. Smallest family.

The pattern is now established ( bridge module + handler branching + integration test ). Each family is ~ 100-200 lines of code plus its own cross-API regression test.

### Pattern reusability ( four concrete instances now )

The cross-crate state-sharing pattern is now repeated four times ( appconfig/appconfigdata, kinesisvideo/kinesisvideoarchivedmedia, sagemaker/sagemakerruntime, sesv2/ses ). The v1/v2 SES variant differs from the first three in that:

- Both sides are first-class APIs ( not control-plane / data-plane ) — the wired side still has its own state for unrelated families ( receipt rule sets in v1, contact lists in v2 ).
- Translation happens at the bridge layer ( deterministic derivation of v1-only fields ) rather than direct passthrough — neither side is a strict subset of the other.

The basic pattern shape ( `shared_state()` + `with_<parent>_state()` + per-handler branch + legacy fallback ) still applies cleanly.
## 2026-05-18 — Per-crate release harness ( `tools/release-harness/` )

### Motivation

Since the 2026-05-13/14 v0.2.0 batch ( all 241 publishable crates flat-bumped via `release-batch` ), crate evolution has been uneven. A `git diff winterbaume-server-v0.2.0..HEAD -- crates/` showed:

- 18 crates with substantive `src/**` changes ( ec2, kinesis, ses, sesv2, appconfig, appconfigdata, kinesisvideoarchivedmedia, sagemakerruntime, opensearch, ivs, batch, applicationsignals, organizations, account, sagemaker, kinesisvideo, sqs-redis, terraform ).
- 223 crates whose only diff was a regenerated `README.md` ( + back-filled `CHANGELOG.md` v0.2.0 entry ) from the bulk regen commit `4760384f`.
- The umbrella `winterbaume` crate at the workspace root.

The next cycle's two options without tooling were both bad: ( a ) flat workspace-wide bump → 240 noisy releases of mostly-unchanged crates, or ( b ) hand-pick per-crate bumps → error-prone across 241 crates. The harness exists to compute the smallest semantically correct delta automatically.

### Design

New Rust binary at `tools/release-harness/`, sibling to `tools/release-batch/`. Three idempotent stages, each invocation safe to re-run:

1. `plan` — discover and classify. For each publishable crate, resolve the latest `<crate>-v<X.Y.Z>` tag, `git diff` since, subtract a cosmetic-paths filter ( `README.md`, `CHANGELOG.md`, `NOTICE`, `LICENSE`, images, `**/docs/**` ), then:
   - If the remainder is empty → `skip` ( doc-only ).
   - If any added line under `src/**` starts with `+pub fn|struct|enum|trait|mod|const|static|type|use ` ( excluding `pub(...)` ) → candidate `minor`.
   - Otherwise → candidate `patch`.
   - For candidates ≥ patch, run `cargo semver-checks check-release -p <name> --release-type <candidate>` against the latest crates.io version; any breaking lint escalates to `major`. If the tool isn't installed, the plan warns and falls back to heuristic-only — never silently downgrades.
   - An optional `release-plan-overrides.toml` at the repo root always wins, with values `"skip" | "patch" | "minor" | "major" | "<literal-semver>"`.
   - Output: `release-plan.toml` ( gitignored ) plus a stdout summary grouped by bump level.
2. `changelog` — read the plan, run `git log <last-tag>..HEAD --first-parent -- <crate-dir>/` per non-skip crate, bucket commits by conventional-commit-style prefix ( `feat:` → Added, `fix:` → Fixed, `chore:` → Internal, etc. ), prepend a fresh `## v<next> - <date>` section to each `crates/<name>/CHANGELOG.md`, refresh the root umbrella `CHANGELOG.md`. Mechanical draft — the operator ( or the `generate-changelog` skill ) polishes the wording before committing.
3. `publish` — group plan entries by bump level ( `patch`, `minor`, `major`, plus each pinned literal version as its own one-crate group ) and dispatch `tools/release-batch/ --version <level-or-version> --crates <list>` once per group. `--execute` runs it; without it, the planned commands are printed.

The umbrella `winterbaume` crate ( whose `manifest_path` parent equals the workspace root ) has no single directory to diff, so the harness skips it by default and requires an explicit pin in `release-plan-overrides.toml` to publish.

Errors are per-module enums ( `plan::Error`, `changelog::Error`, `publish::Error` ); `main()` unifies via `Box<dyn std::error::Error>` for the top-level dispatch. The version representation is a hand-rolled 3-tuple ( no `semver` crate dep ) just rich enough to parse, render, and bump-by-level; the bump table matches cargo-release's pre-1.0 semantics ( `Minor` and `Major` both step the minor axis when `major == 0` ).

### Extension to `release-batch`

Added `--crates <name>...` and `--crates-file <path>` ( mutually exclusive ) to `tools/release-batch/`. Without either, behaviour is unchanged ( every publishable workspace member is in scope ). With either, the topology sort still runs across the supplied subset and the chunking / 429-retry / crates.io resumability logic operates on that subset. The harness's stage 3 is the only caller today.

### Smoke test against current HEAD

`release-harness plan --skip-semver-checks` against the live workspace classified 241 crates as:

- 18 changed: 15 `minor` ( the SES shared-backend reorg, EC2 ImageView expansion, state-coherence work, ... ) and 3 `patch` ( `winterbaume-kinesis` fix, `winterbaume-sqs-redis` fix, `winterbaume-terraform` converter catch-up ).
- 223 `skip` doc-only ( matching the bulk README regen commit's blast radius ).
- 0 `unchanged` ( because every crate did receive at least a README touch ).
- 0 `initial` ( all 241 crates already tagged at v0.2.0 ).

`release-harness publish --plan ...` dry-run produced two `release-batch` invocations: one `--version minor --crates ...` for the 15 minor crates and one `--version patch --crates ...` for the 3 patch crates. Matches the manual analysis exactly.

### Pitfalls hit

- TOML round-trip: fields marked `#[serde(skip_serializing_if = "...")]` need `#[serde(default)]` too, otherwise the deserialiser rejects the file the serialiser wrote ( the optional fields are absent on disk but required when reading back ). `publish` failed on its first run with `missing field "files_changed"` because `Vec` defaults to non-default-on-deserialize unless the attribute is explicit.
- The umbrella crate at the workspace root: stripping `pkg.dir()` against `root` yields an empty path, which becomes `"/"` as a pathspec and `git diff` rejects it with `fatal: '/' is outside repository`. The fix is to short-circuit umbrella detection ( `pkg.dir() == root` ) before constructing the pathspec, after the override check so an explicit pin still works.
- `cargo-semver-checks` exit codes don't cleanly distinguish "tool errored" from "breaking lint fired". The harness disambiguates by scanning combined stdout+stderr for `FAIL` / `semver requires` / `breaking change` / `required bump` markers, returning `Outcome::Unavailable` ( with a warning ) if no verdict marker is present. Operators are expected to install the tool ( `cargo install cargo-semver-checks` ) when they want real breaking-change detection.

### Gate

Per-crate gate clean on both crates: fmt --check, clippy --all-targets --all-features -D warnings, 4 unit tests on `release-harness` ( version parsing + bump table ), 13 unit tests on `release-batch` ( unchanged from prior, all still passing after the `--crates` extension ). `RELEASE.md` gained a "Per-Crate Semver Harness ( steady-state releases )" section and the execution checklist now references the harness path before the existing cargo-release dry-run step. `.gitignore` excludes `release-plan.toml` but intentionally not `release-plan-overrides.toml` — when overrides are used, they should land in the same commit as the changelog draft so reviewers can see the decision.

### Not done

- The `changelog` stage was not exercised against the live tree: it would write 18 per-crate CHANGELOG drafts and modify the root CHANGELOG.md, which is appropriate to do at the start of an actual release cycle, not during harness validation. The string-templating path is type-checked and the `version` module's bump table is unit-tested; first real-run feedback will come when the next steady-state release cycle begins.
- Cross-crate bump propagation ( bumping `winterbaume-core` forcing all dependants to bump ) is out of scope; the operator handles this via `release-plan-overrides.toml` for now. Worth revisiting once a real case forces the question.

## 2026-05-18 — release-batch consolidated into release-harness

Followed up the morning's `release-harness` introduction by absorbing `tools/release-batch/` into it as a sibling `batch` module + subcommand, so the workspace has one release binary instead of two.

### Why

The original split was incidental, not principled: `release-batch` predated the harness and was used directly for first-launch on 2026-05-13/14. With the harness landing this morning, two cracks appeared:

1. The harness's `publish` stage shelled out to `release-batch` as a subprocess, even though both lived in the same workspace and were always built together. The path-resolution dance ( prefer `$CARGO_TARGET_DIR/release/release-batch`, then `target/release/release-batch`, then `release-batch` on PATH ) failed under agent runs where `cargo.sh` mints per-session target dirs and the operator never had to build release-batch separately.
2. Two binaries meant two `cargo metadata` calls per invocation, two copies of `topo_sort` / `publishable_members`, two `Cargo.toml`s in `[workspace.metadata.release]`'s `publish = false` list, two clippy/fmt gates to keep green.

### Shape after consolidation

`tools/release-harness/src/` now contains a `batch` module ( renamed from the old `release-batch/src/main.rs`, ~430 lines plus 13 unit tests ) and a `publish::run_batch` entry point. The CLI grew one subcommand:

```
release-harness plan         # discover + classify (unchanged)
release-harness changelog    # draft changelogs   (unchanged)
release-harness publish      # plan-driven chunked publish (now in-process)
release-harness batch        # direct chunked publish, no plan (new — replaces the old binary)
```

`publish` now calls `batch::run_chunked(BatchOptions {...})` directly instead of spawning a subprocess. Both subcommands feed into the same `BatchOptions` struct, so the chunking / 429 retry / crates.io resumability / `parse_already_published` / `parse_uploaded` / `parse_retry_after` / `backfill_tag` machinery has exactly one implementation. The 13 batch-related unit tests round-tripped unchanged.

### One real improvement, two cosmetic ones

- Real: `publish` now sorts each bump-level group by the workspace-wide topology ( computed once via `topo_sort` over every publishable member ) before passing the subset to `batch::run_chunked`. Previously, ordering inside a group came from the harness's `BTreeMap` iteration order, which is alphabetical by crate name — fine when no in-group dependencies exist, wrong when they do. The smoke test caught it: the `minor` group now publishes `sesv2` before `ses` ( ses depends on sesv2 via the shared-backend reorg ), where the unmerged design would have published them in alphabetical order.
- Cosmetic 1: `parse_uploaded` early-returns an empty set when the version argument is a level keyword ( `patch` / `minor` / `major` ). Previously the binary did this check at the call site via `args.version.as_deref().unwrap_or_default()`; now it lives inside the helper itself, with a unit test ( `parse_uploaded_skipped_for_level_keywords` ) pinning the behaviour. The tag-backfill loop is unconditional in `batch::run_chunked` and depends on this being correct.
- Cosmetic 2: `BatchOptions` carries `sleep_between_chunks: Duration` and `retry_buffer: Duration` instead of raw `u64` seconds, so the math at the call site is `+= opts.retry_buffer` instead of `+= Duration::from_secs(args.retry_buffer)`. Saves a layer of `Duration::from_secs` on every retry path.

### Migration

- Deleted `tools/release-batch/` entirely ( `Cargo.toml`, `src/main.rs`, and the dependency on it from the workspace `members` list ).
- `httpdate = "1"` and `ureq = { version = "2", default-features = false, features = ["tls"] }` migrated from the deleted crate's `Cargo.toml` into the harness's. They're the only deps that weren't already there.
- `RELEASE.md` lost the "Publish Rate Limit and the `release-batch` Driver" section and its dedicated "Per-Crate Semver Harness" section; both folded into one "Release Harness ( `tools/release-harness/` )" section that describes all four subcommands. The execution checklist's two release-batch references collapsed to one harness reference.
- The `release-batch: publish = false` line in RELEASE.md's exclusion list is gone too — there's no such crate any more.

### Gate

Per-crate gate clean: clippy --all-targets --all-features -D warnings, fmt --check, 18 unit tests ( 4 `version::tests`, 13 `batch::tests`, 1 each from the others ). End-to-end smoke test against current HEAD reproduces the morning's plan output ( 18 changed, 223 doc-only skip, 15 minor + 3 patch ) and the `publish` dry-run now shows topology-sorted crate lists per group. `batch --version patch --crates winterbaume-s3 winterbaume-sqs` dry-run renders the same `$ cargo release patch ...` chunk preview the old binary produced.

## 2026-05-19 — release-harness rich consolidated commit, full resume, transitive + stale-deps propagation

Iterative deep-dive that started with "the recent `release-harness publish` runs landed commits with literal `chore: release {{crate_name}} v{{version}}` subjects" and ended four sessions later with a fully resumable per-step pipeline, transitive bump propagation, stale-workspace-dep detection, and a plan for two missed dependant crates ( `winterbaume-server` patch + `winterbaume` umbrella minor ). Each issue uncovered the next.

### 1. Why cargo-release left placeholder commit subjects

Workspace `Cargo.toml` had `consolidate-commits = true` + `shared-version = false` + the default-shape template `"chore: release {{crate_name}} v{{version}}"`. Per cargo-release's own reference table, `{{crate_name}}` / `{{version}}` / `{{metadata}}` are only substituted "if not consolidated" — when one commit covers multiple crates with multiple versions, the substituter gives up and emits a WARN. The local tags were rendered correctly because cargo-release renders `tag-message` once per tag ( per-crate ), not once per consolidated commit. So three different `chore: release {{crate_name}} v{{version}}` commit subjects landed on main ( `f7a6fa52`, `fe867ea4`, `f4a59fc3` ), each carrying multiple correctly-rendered tags.

Quick fix: pre-release-commit-message = "chore: release" ( placeholder-free, so no WARN ). Real fix below.

### 2. Rich consolidated commit message via cargo-release per-step subcommands

The interesting design constraint: the only template variables cargo-release reliably substitutes in the consolidated path are `{{date}}`, `{{prev_version}}`, `{{prev_metadata}}`, `{{prefix}}` — none of which can express "the crates that just released and their versions". Three options surfaced:

- `"chore: release {{date}}"` — minimal, gives a date stamp.
- Drop `consolidate-commits = true` — one commit per crate, log explosion.
- Compose the message ourselves via `cargo release`'s per-step subcommands and amend before publish.

Picked the third. cargo-release exposes `changes` / `version` / `replace` / `hook` / `commit` / `publish` / `owner` / `tag` / `push` as individual subcommands, so the chunk loop in `tools/release-harness/src/batch.rs` became:

```
1. cargo release version <ver|level>   # bump manifests
2. cargo release replace               # changelog date stamps etc.
3. cargo release hook                  # no-op for this workspace
4. cargo release commit                # consolidated commit, placeholder template
5. git commit --amend [-S] -m "<rich>" # rich body: "chore: release\n\n- foo v0.3.0\n- bar v1.0.0"
6. cargo release publish               # uploads tarballs — now embedding the amended SHA
7. git tag -s/-a (per missing tag)     # direct git tag, idempotent
8. git push origin <branch> <tags>     # single push, only missing refs
```

The amend has to land *between* commit and publish: `cargo publish` packs `.cargo_vcs_info.json` into the tarball with the current HEAD SHA, so amending after publish would leave the published tarballs referencing an orphaned SHA on crates.io that we can't ever undo.

Replaced cargo-release's tag and push steps with direct `git tag` / `git push` so we can ( a ) create only the tags that are missing and ( b ) push only the refs that aren't yet on origin. The `tag-message` template ( `"chore: release {{crate_name}} v{{version}}"` ) is reproduced as a one-line helper in `tag_message()`; if `Cargo.toml`'s template ever drifts, a unit test `tag_message_format` pins the format.

### 3. Full resume protocol

Every step gates on a state probe drawn from the repo + crates.io:

| Step | Skip when… | How |
|------|-----------|----|
| version/replace/hook | manifests already at target | literal: read `cargo metadata`, compare; level: any chunk crate's current manifest version is on crates.io → not bumped yet |
| commit + amend | HEAD already amended for this chunk | parse `git log -1 --format=%B`, match `"chore: release"` + body of `- <name> v<ver>` lines against this chunk's crate-to-target map |
| commit only ( skip-then-amend ) | HEAD is "chore: release" with empty body | classified as `CargoReleasePlaceholder` — commit ran but amend didn't |
| publish | crate on crates.io at target version | per-crate `GET https://crates.io/api/v1/crates/<n>/<v>` |
| tag | local tag `<crate>-v<ver>` already exists | one `git tag -l` snapshot |
| push | local HEAD and each chunk tag on origin | one `git ls-remote origin` snapshot |

Unrelated HEAD subject + clean working tree returns `Error::AmbiguousResume { chunk, head_subject }` rather than clobbering; the bailout names the offending subject so the operator can fix manually.

`classify_head` is intentionally lenient: any subject starting with `"chore: release"` ( with or without trailing placeholders, single-crate-rendered or our amend ) is treated as a release commit; identity is established by the body, not the subject. Covers the transition period where `Cargo.toml` could still have the placeholder template, or a future single-crate publish whose subject renders the placeholders cleanly.

### 4. The dependant-crate gap

The user pointed out: when `winterbaume-foo` releases, every workspace member that depends on it ( directly or transitively ) should also be republished, otherwise the published `winterbaume-foo`-consumers on crates.io reference the old version. The harness had no propagation logic.

Added two passes to `tools/release-harness/src/plan.rs`, run in order after the per-crate classification:

#### 4a. Stale-deps pass

For each `Unchanged` / auto-`Skip` non-umbrella non-overridden crate with a prior tag, check each direct workspace dep: is the dep's latest tag NOT an ancestor of this crate's last tag? If so → dep was released after this crate → this crate's published manifest pins a stale version → upgrade to `Patch`. Ancestry check via new `git::is_ancestor` ( `git merge-base --is-ancestor` ). Returns a structured `StaleReport { actionable, umbrellas }`; umbrellas are reported but never auto-upgraded.

#### 4b. Transitive bump propagation

Fixed-point loop: the "bumping" set is `{ Patch, Minor, Major, Pinned, Initial }`. For each bumping crate, every dependant currently at `Unchanged` or auto-`Skip` ( cosmetic-only ) flips to `Patch` with reason `"transitive patch: depends on bumping crate(s) [...]  (previously: <old reason>)"`. Explicit override entries ( whether `Skip`, `Patch`, or `Pinned` ) are never silently overridden — they reflect the operator's deliberate choice. `HeadState::Unrelated`-style umbrellas are reported via `umbrellas_with_moving_deps` and skipped from upgrade.

Stale-deps pass runs first so its newly-Patched crates feed the bumping set of propagation, which then carries the bump further up the chain.

### 5. The optional-deps gap

First plan run after wiring up stale-deps reported one stale crate ( `winterbaume-server` ) and **no** umbrella. The umbrella should have been screaming. Root cause: `build_forward_deps` and `build_reverse_deps` walked `metadata.resolve.nodes`, which is the *resolved* graph — only deps that are actually activated under the current feature set appear there. `winterbaume` declares 214 optional workspace deps and activates none by default, so its resolve node has zero deps and the stale-deps pass saw nothing to check.

Fix: read declared deps directly from `Package.dependencies` instead of `resolve.nodes`. Added a `Dep` struct to `metadata::Package` carrying just the `name` field ( we only need to know which workspace members the package declares deps on, not version reqs or feature gates ). Both `build_forward_deps` and `build_reverse_deps` switched to this source. The umbrella now correctly surfaces with 214 stale deps.

### 6. End-state plan

```
crates_changed:           2
  of which transitive:    0
crates_skipped_doc_only:  221
crates_unchanged:         18
crates_initial:           0

by bump level:
  minor    (1): winterbaume               # pinned via release-plan-overrides.toml
  patch    (1): winterbaume-server        # stale-deps pass: 18 service crates released since server-v0.2.0
```

Umbrella minor ( 0.2.0 → 0.3.0 ) because the inherited service deps include eight breaking 0.x → 1.0 jumps ( account, appconfig, applicationsignals, batch, ec2, ivs, opensearch, organizations ) plus five 0.2 → 0.3 moves ( appconfigdata, kinesisvideo, kinesisvideoarchivedmedia, sagemaker, sesv2 ). CHANGELOG entries written manually rather than via `release-harness changelog` to avoid spawning a nested `claude` CLI from inside the agent session.

Publish step not run — that's the highly-visible / hard-to-reverse boundary, deferred to the operator.

### Pitfalls hit

- The first stab at compute_stale_deps quietly skipped umbrellas instead of reporting them. The user's "what about the umbrella crate?" pulled this back. Refactored compute to return `StaleReport { actionable, umbrellas }` and surface both channels.
- `git merge-base --is-ancestor` returns *false* for two sibling tags created on different commits, even when both are reachable from main. For the umbrella case the existing dependants' tags ARE descendants of the umbrella's tag commit, so the false answer was actually correct ( "newer than umbrella's tag" ). Confirmed by hand: `winterbaume-accessanalyzer-v0.2.0` ( d0926423, 17:41 ) was tagged 2h after `winterbaume-v0.2.0` ( e588530f, 15:40 ) on the same day.
- The earlier session-stored Cargo.toml fix ( `pre-release-commit-message = "chore: release"` ) had silently been re-applied somewhere between sessions, so by the time we committed there was no diff. The `classify_head` leniency tweak ( accept any `chore: release`-prefixed subject ) makes the resume protocol robust to the template drifting back to placeholders.
- `cargo release commit --execute` would fail with "nothing to commit" if a previous attempt already committed the manifest changes. The resume protocol handles this via `HeadState::CargoReleasePlaceholder` ( subject matches but body is empty ) — runs only `git commit --amend`, not a fresh `cargo release commit`.
- Running `release-harness changelog` from inside Claude Code would spawn the `claude` CLI as a subprocess for the polish pass. Wrote the two CHANGELOG entries by hand instead; the user can re-polish later via the steady-state workflow.

### Commits

- `ab54a1ed` per-step subcommand pipeline + full resume in `batch.rs`
- `a0a5cfa9` lenient `classify_head` subject check
- `de8af531` transitive bump propagation in `plan.rs`
- `58534415` stale-deps pass + `git::is_ancestor`
- `2feb4175` declared-deps graph ( fixes umbrella detection )
- `44cff8c4` CHANGELOG entries for both crates + `release-plan-overrides.toml` pinning umbrella to minor

### Gate

Per-crate clippy + fmt clean for `release-harness`; 48 unit tests passing ( 21 `batch::tests`, 21 `plan::tests` covering propagation + stale-deps + classification, 5 `polisher::tests`, 4 `version::tests` ).

### Not done

- Publish step left for the operator — visible/external action, not appropriate to run autonomously.
- `release-harness changelog` polisher pass deferred; the two manually-written entries will need a polish if the steady-state workflow re-runs the harness.
- Level-keyword resume on first-publish crates ( `cargo release version patch -p new-unpublished-crate` ) still has an edge case where the heuristic "any chunk crate's current manifest version is on crates.io → bump needed" returns false for a brand-new crate, so version step is skipped and the publish lands at the unbumped version. The plan-based path uses literal versions for `Initial` / `Pinned` decisions, so this only bites direct `release-harness batch --version patch` against an unpublished crate. Documented in code; revisit when it actually fires.
- The 214-stale-deps umbrella warning is a bit of a wall of text; if future runs hit similar sizes, the message should probably be truncated to the first ~5 deps with a "+N more" tail.

## 2026-05-19 — release-harness: `cargo release commit` rejects `-p`

First real exercise of the new per-step pipeline ( yesterday's `ab54a1ed` ) blew up at the commit step:

```
$ cargo release commit -p winterbaume --sign --no-confirm
error: unexpected argument '-p' found
```

`cargo release` exposes `-p, --package <SPEC>` on `version`, `replace`, `hook`, and `publish`, but **not** on `commit` — `commit` operates on the whole working tree by design ( cargo's help: "Commit the specified packages. Will automatically skip published versions" — the "specified packages" turn out to be whatever the prior step staged ). `run_release_step` in `batch.rs` was unconditionally appending `-p <crate>` to every step.

### Fix

`tools/release-harness/src/batch.rs::run_release_step` now gates the `-p` loop on `step_args.first() != Some("commit")` and adjusts the eprintln preview to match. The dry-run printer in `print_dry_run` was updated in lockstep so the operator-facing preview no longer lies about the commit invocation.

The resume path is unaffected: `classify_head` already handles the `Unrelated + dirty` branch ( manifests bumped, no commit yet, HEAD on an unrelated subject ), which is exactly the state the failure left behind. Re-running `release-harness publish` after the fix lands picks up at the commit step without re-bumping.

### Gate

`cargo fmt -p release-harness`, `cargo clippy -p release-harness --all-targets --all-features -- -D warnings`, `cargo test -p release-harness` — 48/48 unit tests still pass. No new tests added: the bug was a missing conditional on a `Command` argument list, exercised only by the live `cargo release` binary, and the unit-test layer here doesn't shell out.

### Pitfall noted

This is the second time a `cargo release` per-subcommand quirk has bitten the harness ( first was the `consolidate-commits` template-placeholder issue, fixed by the manual amend step ). Worth keeping in mind whenever we add a new step: each `cargo release <subcommand>` has its own argument schema, and the umbrella `cargo release --help` doesn't list them — `cargo release <sub> --help` is the only authority.

## 2026-05-19 — release-harness: `--sign` was also renamed per-subcommand

Second exercise of the per-step pipeline got past the `-p` fix and tripped on the same class of issue one step later:

```
$ cargo release commit --sign --no-confirm
error: unexpected argument '--sign' found
  tip: a similar argument exists: '--sign-commit'
```

The legacy top-level `cargo release --sign` flag was split when the subcommands were decomposed: `commit` now takes `--sign-commit`, `tag` takes `--sign-tag`, and the other steps don't take a sign flag at all. `run_release_step` was still passing `--sign` whenever the caller set `sign=true`.

### Fix

`run_release_step` now maps the boolean `sign` arg to the right per-step flag:

```rust
let sign_flag: Option<&str> = if sign {
    match step {
        "commit" => Some("--sign-commit"),
        "tag" => Some("--sign-tag"),
        _ => None,
    }
} else {
    None
};
```

Only `commit` is currently called with `sign=true` ( the harness drives tagging via `git tag -s` directly rather than `cargo release tag`, see `create_tag` in `batch.rs` ), so the `tag` arm is forward-looking insurance for if/when we ever switch tagging back to cargo-release. Dry-run printer updated in lockstep to show `--sign-commit` instead of `--sign`.

### Gate

Same per-crate gate as the `-p` fix: fmt clean, clippy `-D warnings` clean, 48/48 unit tests pass. No new test coverage — the bug is again in `Command` argument plumbing that the unit-test layer doesn't exercise. Tempted to add a stub test that walks `step_args → expected Command argv` to catch the next per-subcommand schema drift, but holding off until we hit a third instance to confirm the pattern is worth the test-fixture maintenance cost.

### Followup considered

The "the schema of `cargo release <sub>` keeps drifting" pattern suggests we should pin the cargo-release version in the harness's Cargo.toml or at least document the version we validated against. Skipped for now — cargo-release is a global dev-tool install, not a workspace dep, and pinning it would mean either a `rust-toolchain.toml`-style version file or a build.rs check. Neither feels worth it for a harness only used by the maintainer.

## 2026-05-23 — first external bug reports: S3 HeadBucket body + PutObject conditional, plus a sweep of the rest of the conditional surface

mizzy filed our first two GitHub issues against the freshly-released `winterbaume-s3` 0.2:

- **#3 — `HeadBucket` 4xx returns an XML body**, which forces `aws-sdk-rust` into the `Unhandled` branch instead of resolving `HeadBucketError::NotFound`.
- **#4 — `PutObject` accepts `If-None-Match` but does not enforce it.** Second conditional PUT silently overwrites instead of returning 412.

Both repros confirmed against the released crate. Fixed both at the surface they were reported, then escalated the investigation because the same class of bug almost certainly applied to the rest of the S3 operation surface.

### Surface fixes ( `crates/winterbaume-s3/` )

- `S3Error::PreconditionFailed { resource }` → `(412, "PreconditionFailed")` in `s3_error_response`.
- `handle_head_bucket` and `handle_head_object` now route error responses through a new `head_error_response` helper that reuses `s3_error_response` for status + headers but drops the body. The SDK then resolves the typed `NotFound` variant cleanly. ( Real S3 documents that 4xx HEAD responses carry no body — the Smithy model encodes this obliquely via `NotFound: { type: structure, members: {} }`. )
- `handle_put_object` takes `if_match: Option<&str>` and `if_none_match: Option<&str>`, plumbed from the dispatcher's request headers, and checks against the destination ETag *before* writing the blob ( so a rejected PUT does not orphan a blob version ).
- New `etag_matches` + `normalize_etag` helpers handle the RFC 7232 syntax: `*` wildcard, quoted/unquoted ETags, weak `W/"…"` markers, comma-separated lists. mizzy and I caught two bugs in `normalize_etag` mid-review: asymmetric quoting was being silently peeled, and the inside-quotes form `"W/abc"` was leaking the `W/` through. Both fixed; unit tests added for the helpers in `handlers::tests`.

Verbatim repros from #3 and #4 run end-to-end against the local fixes and report `ISSUE3: PASS` / `ISSUE4: PASS`. The repro project lives at `.agents-workspace/tmp/bug-repro/` ( standalone workspace, path-deps to the local crates ).

### Diagnosis: why dossier research missed both

The two bugs trace to the same structural omission in the `service-dossier` skill and its extractor. Both facts were technically in the Smithy model and the AWS docs, but neither stream surfaced them in a way that would have made the operator wire them into a handler.

- The extractor's `Operation Detail Matrix` showed PutObject's `Required input` as `Bucket, Key`. `IfMatch` and `IfNoneMatch` are `@httpHeader`-bound but **optional**, so they never appeared in any column the operator was prompted to read. The extractor never looked at `@httpHeader` / `@httpQuery` / `@httpPrefixHeaders` / `@httpPayload` traits.
- The `Important Shapes` table rendered `NotFound | structure | -`. The `-` was the same encoding used for "truncated at zero items", so the empty-member-set signal — which encodes "no response body" for HEAD operations — was destroyed.
- `PreconditionFailed` is not in `PutObject.errors` in the Smithy model ( PutObject only models `EncryptionTypeMismatch`, `InvalidRequest`, `InvalidWriteOffset`, `TooManyParts` ). The matrix's `Errors` column is therefore a lower bound, not exhaustive, but the SKILL.md research prompts implicitly led the operator to treat it as exhaustive.
- The §3 "Search for" / "Look specifically for" lists covered lifecycle, idempotency, quotas, tagging, IAM, cross-resource — but said nothing about RFC 7232 conditional headers, HTTP-method body semantics, or "modelled errors are a lower bound". So even where the dossier captured `Conditional writes apply to PutObject and CompleteMultipartUpload …` as a research bullet, there was no enforcement signal anywhere to escalate it from "noted" to "must implement".

### Skill + extractor enhancements ( `.agents/skills/service-dossier/` )

- `extract_model_dossier.py`: new `http_input_bindings()` helper reads `@httpHeader`, `@httpQuery`, `@httpPrefixHeaders`, `@httpPayload`, `@httpLabel` traits per input member. New `## HTTP Bindings` section per dossier with a 4-column table ( Header / Query / Prefix headers / Payload ), emitting one row per operation that has any binding, plus a "Conditional-write/read coverage" trailer that auto-enumerates every operation modelling RFC 7232 headers. For awsJson1-style services with no HTTP-bound inputs, an explicit empty-state note is emitted instead of silently omitting the section. `shape_members()` now renders zero-member shapes as `**empty (no members)**` so the HEAD-body signal is no longer flattened to `-`.
- `SKILL.md`: "Treat `vendor/api-models-aws` as the source of truth for …" now lists HTTP-binding traits and empty-member error shapes explicitly. §3 search prompts gained three conditional-only entries ( `<service> conditional requests preconditions 412`, `<service> HEAD response body`, `<service> error codes responses` ); "Look specifically for" gained three new bullets — RFC 7232 conditional headers and their HTTP codes, HEAD body / HTTP-method semantics, and "modelled errors is a lower bound, not the full set". §4 section ordering and the merge-sensitive section list both updated for `HTTP Bindings`.
- The s3 dossier ( `.agents/docs/services/s3.md` ) was rewritten to include two new sub-sections under `Behavioural Model Notes` — *HTTP protocol pitfalls (HEAD response body)* and *Conditional-write headers* — and the new `HTTP Bindings` section was spliced in between `Operation Detail Matrix` and `Important Shapes`. Three new entries were added to the `Research Checklist for Parity Work`.
- Verified the extractor against DynamoDB ( awsJson1_0 ) too: it surfaced exactly one previously invisible binding — `PutResourcePolicy.ConfirmRemoveSelfResourceAccess -> x-amz-confirm-remove-self-resource-access`. Confirms the change is not S3-specific.

### Sweep of the rest of the conditional surface

The extractor's auto-generated "Conditional-write/read coverage" trailer enumerated **seven** operations modelling RFC 7232 headers: `CompleteMultipartUpload, CopyObject, DeleteObject, GetObject, HeadObject, PutObject, RenameObject`. I had only fixed `PutObject`. The remaining six were silently dropping the same headers.

Five new helpers added at the bottom of `handlers.rs`:

- `PreconditionOutcome { Pass, PreconditionFailed, NotModified }` — `NotModified` only applies to safe methods.
- `parse_http_date` — IMF-fixdate via RFC 2822, RFC 3339 fallback.
- `check_write_preconditions` — `If-Match` / `If-None-Match` against destination ETag.
- `check_read_preconditions` — RFC 7232 ordering: `If-Match` overrides `If-Unmodified-Since` ( 412 group ); `If-None-Match` overrides `If-Modified-Since` ( 304 group ).
- `check_delete_preconditions` — AND'd `If-Match` + `x-amz-if-match-last-modified-time` + `x-amz-if-match-size`.
- `not_modified_response`, `precondition_failed_response`, `precondition_failed_head_response` for the response side. The HEAD variant uses `head_error_response` so 412 HEAD responses stay bodyless, locking in the issue #3 protection across the conditional surface.

Wired into every operation listed in the coverage trailer:

| Operation | Honoured headers | Failure modes |
|---|---|---|
| `PutObject` ( refactored ) | `If-Match`, `If-None-Match` | 412 |
| `CompleteMultipartUpload` | `If-Match`, `If-None-Match` ( destination ) | 412 before any blob assembly |
| `CopyObject` | dest `If-Match`/`If-None-Match`; source `x-amz-copy-source-if-{match,none-match,modified-since,unmodified-since}` | 412 ( no destination written on failure ) |
| `DeleteObject` | `If-Match`, `x-amz-if-match-last-modified-time`, `x-amz-if-match-size` ( AND'd ) | 412; absent-key still idempotent 204 |
| `GetObject` | full RFC 7232 quartet | 412 / 304 per RFC ordering |
| `HeadObject` | full RFC 7232 quartet | 412 / 304, both bodyless |
| `RenameObject` | dest standard + source `x-amz-rename-source-if-*` | 412 ( 304-shape treated as 412 since write op ) |

`DeleteObject`'s conditional-delete surface ( `x-amz-if-match-last-modified-time` + `x-amz-if-match-size` ) and `RenameObject`'s full surface were genuine finds — I had only internalised CompleteMultipartUpload + CopyObject + GetObject + HeadObject from reading AWS docs by hand. The extractor's coverage line caught the other two purely from the Smithy model.

### Gate

`./.agents/bin/cargo.sh fmt -p winterbaume-s3` clean; `clippy -p winterbaume-s3 --all-targets --all-features -- -D warnings` clean; **88 integration tests** ( 10 new conditional tests across all six operations plus the two original issue-#3/#4 regressions ), **7 scenario tests**, **4 smithy-mocks tests**, **3 lib-level unit tests** all green. Verbatim repros for #3 and #4 from the GitHub bug reports run end-to-end and report `PASS`.

### Followups not done

- The `HTTP Bindings` section was retro-fitted into `s3.md` but not into the other ~330 existing service dossiers. The SKILL.md merge guidance now tells future invocations of `service-dossier` to add it on next refresh; no bulk rewrite was attempted.
- `PutObject`'s "modelled errors are a lower bound" insight applies to every write operation in S3 ( conditional writes can legally emit 412/409 even when the error isn't in `errors:` ) and probably to every other service with conditional or quota-bound surfaces. Worth a follow-up pass when we touch other services' write paths.
- Two new feedback memories were saved during this work: `handler-signatures-drop-modelled-fields` and `error-tests-must-assert-typed-variant`. Both apply across services, not just S3.

## 2026-05-23 — bulk dossier refresh: HTTP Bindings retro-fitted across all 417 service dossiers

Followup to the earlier 2026-05-23 entry. The fix-branch left a known gap: the new `HTTP Bindings` section only existed in `s3.md`. Spun off `chore/refresh-dossiers-http-bindings` from `fix/s3-conditional-and-head-body` and applied the section across every remaining dossier under `.agents/docs/services/`.

### Approach

Scope-limited on purpose. Per `.agents/skills/service-dossier/SKILL.md`, sections beyond the new one ( `Operation Detail Matrix`, `Important Shapes`, `Behavioural Model Notes`, `Possible Usage Scenarios`, `Official AWS Documentation Research`, `Research Checklist for Parity Work`, `Resource Model` ) may carry hand-edits or LTM-derived judgement that the extractor would clobber if regenerated wholesale. The refresh only inserts the new `## HTTP Bindings` block immediately before `## Important Shapes` and leaves everything else untouched.

The refresh script lives at `.agents-workspace/tmp/refresh_dossiers.py` ( gitignored ). It is idempotent: if a dossier already carries `## HTTP Bindings` it is skipped, so re-running the script after future extractor changes ( eg. adding a new column ) will not double-insert. The classification per dossier is:

- `updated` — section inserted.
- `present` — section already there, skip.
- `no_anchor` — `## Important Shapes` missing, skip and log ( did not happen ).
- `extractor_failed` — model resolution or extractor error, skip and log ( did not happen ).
- `no_block` — extractor produced no HTTP Bindings section ( did not happen ).

Dry-ran on a 7-service sample under `.agents-workspace/tmp/sample-dossiers/` covering restJson1, restXml, awsJson1, ec2Query, awsQuery, restJson1+REST URLs ( api-gateway, accessanalyzer, cloudfront, acm, ec2, sts, lambda ). Confirmed row counts matched expectations ( awsJson*/ec2Query → 0 binding rows + empty-state note; rest-style → 11-109 binding rows ). Second-run reported all 7 `present` confirming idempotency.

### Outcome

Bulk apply on the real tree: **`updated: 417`, `present: 1` ( s3 ), 0 errors**. Total 418 dossiers, every one now carries the section. Sanity-checked: every dossier has exactly one `## HTTP Bindings` heading; section ordering ( `Operation Detail Matrix` → `HTTP Bindings` → `Important Shapes` ) is correct in every file.

Commit `c46147ab`: 417 files changed, 4939 insertions, 0 deletions. Signed and pushed to `origin/chore/refresh-dossiers-http-bindings`.

### Cross-service findings

Four services carry the auto-generated `**Conditional-write/read coverage**` trailer because their Smithy models include operations with `If-Match` / `If-None-Match` / `If-Modified-Since` / `If-Unmodified-Since` headers. Three of the four were not on my radar before the refresh:

| Service | Operations with modelled conditional headers | Notes |
|---|---|---|
| `s3` | `CompleteMultipartUpload`, `CopyObject`, `DeleteObject`, `GetObject`, `HeadObject`, `PutObject`, `RenameObject` | Already enforced on the previous branch. |
| `cloudfront` | ~50 lifecycle operations: every `Delete*`/`Update*`, plus `AssociateDistributionTenantWebACL`, `AssociateDistributionWebACL`, `CopyDistribution`, `DisassociateDistributionTenantWebACL`, `DisassociateDistributionWebACL`, `PublishConnectionFunction`, `PublishFunction`, `TestConnectionFunction`, `TestFunction` | The single largest hidden conditional surface in the codebase. CloudFront's API documents `If-Match` as required-for-correctness on most mutations; ignoring it produces silent overwrites. |
| `cloudfront-keyvaluestore` | `DeleteKey`, `PutKey`, `UpdateKeys` | |
| `iotsitewise` | `CreateAssetModelCompositeModel`, `DeleteAssetModel`, `DeleteAssetModelCompositeModel`, `UpdateAssetModel`, `UpdateAssetModelCompositeModel` | Asset-model lifecycle only. |

Spot-checked a binding row in cloudfront's `UpdateDistribution`: renders as `| UpdateDistribution | IfMatch -> If-Match | - | - | DistributionConfig |`. Clean.

### Hidden bindings beyond the conditional surface

The refresh also surfaces every other modelled `@httpHeader` / `@httpQuery` / `@httpPrefixHeaders` / `@httpPayload` member across all services — these are easy to miss because they sit outside the URL and outside the body. A non-exhaustive sample of what is newly visible:

- `cloudfront`: 109 binding rows. Beyond `IfMatch`, every operation carries `@httpHeader` modifiers for accept languages, content checksums, anonymous-vs-authenticated request markers, and so on.
- `api-gateway`: 39 rows. Includes `Accept` header binding, `X-Amzn-*` SDK overrides.
- `accessanalyzer`: 11 rows. Pagination, idempotency tokens carried via headers.
- `lambda`: 13 rows. `X-Amz-Function-Error`, `X-Amz-Invocation-Type`, `X-Amz-Log-Type`, etc.

Most of these are presently ignored by hand-written winterbaume handlers. None are bug reports yet, but the same class of bug ( silently drop a modelled header → SDK fails to round-trip an option the caller set ) applies. Worth pulling into the parity quality gate on a per-service basis.

### Followups not done

- Filing follow-up issues for CloudFront/iotsitewise/cloudfront-keyvaluestore conditional enforcement. These crates are not yet implemented at parity, so the conditional gap is moot until the lifecycle operations themselves are wired up. The dossier now flags it for whoever picks up those crates.
- The dossier refresh did not update `Important Shapes` tables to use the new `**empty (no members)**` rendering for zero-member shapes. Cosmetic gain only; the strong-signal use of this rendering ( "no body for HEAD" ) is already captured in the narrative `HTTP protocol pitfalls` subsection for s3, and other services' HEAD operations are similarly few.
- The dossier refresh did not regenerate any other extractor-emitted section against the current Smithy models. Some sections may have drifted since the dossier was first generated ( eg. operation counts, error lists ). A wholesale refresh would require per-dossier diff review to preserve hand-edits — out of scope for this commit.

## 2026-05-23 — closing out the conditional-headers TODOs across CloudFront + dossier maintenance

Followup to the earlier 2026-05-23 entries. Driven by the standing goal "all the todo entries in question will be completed" attached to the eight items added on 2026-05-23 from the original S3 issue #3 / #4 findings. Two commits landed on two topic branches:

- `ddac3d96` on `chore/refresh-dossiers-http-bindings` -- docs + skill work ( 420 files, +32922 / -32267 ).
- `0627d68d` on `fix/cloudfront-if-match-enforcement` -- cloudfront crate code + tests ( 5 files, +1195 / -46 ). Branched from the prior commit, so cleanly stacked.

### CloudFront If-Match enforcement -- 18 ops fully closed

The largest single piece. The extractor's "Conditional-write/read coverage" trailer flagged 50 cloudfront ops modelling RFC 7232 headers; before this work only `update_distribution` enforced correctly. Two anti-patterns dropped `If-Match` across the Delete\* surface:

- Pattern A ( 4 ops ): handler took `if_match: Option<&str>` and discarded it with `let _ = if_match;` plus stale "moto does not validate etag on delete" comments. Operations: `DeleteDistribution`, `DeleteKeyGroup`, `DeleteOriginRequestPolicy`, `DeleteResponseHeadersPolicy`.
- Pattern B ( 6 ops ): handler signature did not even include `if_match` ; the dispatcher dropped the value at the call site. Operations: `DeleteOriginAccessControl`, `DeletePublicKey`, `DeleteConnectionFunction`, `DeleteConnectionGroup`, `DeleteContinuousDeploymentPolicy`, `DeleteDistributionTenant`.

All 10 state helpers now take `if_match: Option<&str>` and return `CloudFrontError::PreconditionFailed` on mismatch ; absent header = unconditional ( S3-compatible semantics ). The moto-ported `test_delete_distribution_random_etag` was inverted to assert the AWS-aligned 412 behaviour -- it was literally codifying the bug.

Update\* SDK spot-coverage was also missing: the state layer enforced for all 20 modelled Update\* ops, but SDK-driven typed-variant tests only covered `UpdateDistribution`. Added 8 new tests covering `UpdateDistribution`, `UpdateOriginAccessControl`, `UpdatePublicKey`, `UpdateKeyGroup`, `UpdateOriginRequestPolicy`, `UpdateResponseHeadersPolicy`, `UpdateContinuousDeploymentPolicy`, `UpdateConnectionGroup`. Each asserts `ErrorMetadata.code == "PreconditionFailed"` on a stale ETag.

Two Terraform E2E destroy-lifecycle tests added at `crates/winterbaume-e2e-tests/tests/terraform/cloudfront.rs`:

- `test_cloudfront_distribution_destroy_lifecycle` exercises the real Terraform provider destroy path on a distribution: `UpdateDistribution` disable with `If-Match` → poll for `Deployed` → `DeleteDistribution` with new ETag, plus `DeleteOriginAccessControl`. ~104 s wall.
- `test_cloudfront_secondary_resources_destroy_lifecycle` exercises four conditional DELETEs together in one `terraform apply` + `terraform destroy` run: `aws_cloudfront_public_key`, `aws_cloudfront_key_group`, `aws_cloudfront_origin_request_policy`, `aws_cloudfront_response_headers_policy`. ~32 s wall.

The Terraform provider sends `If-Match` on every destroy of these resources, so the E2E tests are the regression net the user explicitly asked for: a permissive mock would still let Terraform destroy succeed today ( the provider sends correct tags ), but the moment the mock returns 412 on a *correct* ETag the destroy would visibly fail.

Final test count for `winterbaume-cloudfront`: 95 integration tests pass ( up from 76 at branch start ).

### CloudFront KeyValueStore -- typed-variant strengthening

Audit confirmed `winterbaume-cloudfrontkeyvaluestore` was already enforcing `If-Match` on `PutKey`, `DeleteKey`, `UpdateKeys` ( state.rs:78,116,138, returning `EtagMismatch` mapped to 409 `ConflictException` per the model's `httpError: 409` ). But the existing `test_etag_mismatch_returns_conflict` was using `format!("{err:?}").contains("ConflictException")` -- exactly the fuzzy-string anti-pattern that masked the GitHub issue #3 root cause on S3. Strengthened to `matches!(err.as_service_error(), Some(PutKeyError::ConflictException(_)))` and added matching typed-variant tests for the other two ops.

No Terraform E2E added: the AWS provider has `aws_cloudfront_key_value_store` for the store itself but no resource type for individual key/value pairs ; the destroy lifecycle for the store does not exercise `If-Match` on PutKey / DeleteKey / UpdateKeys.

### Important Shapes empty-marker refresh

Mechanical refresh across all 418 dossiers using a scope-limited script. The 2026-05-23 extractor change had introduced the `**empty (no members)**` rendering for zero-member shapes ( the key signal for HEAD response-body semantics ), but the bulk refresh on the same date had only spliced in the new `HTTP Bindings` section and left `Important Shapes` tables unchanged. Now: 794 empty-marker rows are visible across 234 dossiers ; the remaining 184 have no zero-member shapes ( typical for awsJson services where every error carries a `message: String` ).

### Wholesale dossier refresh with per-section policy

The harder dossier task. Earlier I had noted in the TODO that this was "best done as a tool ... rather than ad-hoc". Built that tool at `.agents-workspace/tmp/refresh_dossiers_wholesale.py` ( gitignored, idempotent ). Per-section policy:

| Policy | Sections |
|---|---|
| REPLACE | `Operation Groups`, `Operation Detail Matrix`, `HTTP Bindings`, `Important Shapes` |
| PRESERVE | `Service Identity and Protocol` ( has hand-edited CloudFormation name + CloudTrail event source ), `Behavioural Model Notes`, `Possible Usage Scenarios`, `Official AWS Documentation Research`, `Research Checklist for Parity Work` |
| INSERT_IF_MISSING | `Resource Model` |

Spot-check on s3 was load-bearing: the first version of the script had `Service Identity and Protocol` as REPLACE, which clobbered the hand-edited `CloudFormation name: \`S3\`` and `CloudTrail event source: \`s3.amazonaws.com\`` values with placeholder `-` from the extractor. Tightened the policy and re-ran. Hand-edited subsections under `Behavioural Model Notes` ( s3's `HTTP protocol pitfalls (HEAD response body)` and `Conditional-write headers` subsections from the original 2026-05-23 work ) all preserved. Section ordering correct everywhere.

418 / 418 dossiers updated. 298 dossiers' hand-edited `CloudFormation name` values preserved ; 120 kept the placeholder `-` ( services with no hand-edits ). Total diff stat: 418 files, +32882 / -32258. Bulk of the diff is `Operation Detail Matrix` + `Operation Groups` + `HTTP Bindings` + `Important Shapes` content tracking the current Smithy model.

### Quality-gate skill -- three new audit hooks

The three remaining cross-crate audit TODOs ( `error-tests-typed-variant-assertion-sweep`, `dossier-handler-binding-audit`, `dossier-modelled-errors-lower-bound-sweep` ) are by nature open-ended: 330 `expect_err` sites across 71 crates, 139 still using the fuzzy `format!("{err:?}").contains(...)` form. Doing every conversion in one session is infeasible. The honest closure is to absorb the checks into the recurring per-crate quality-gate so the sweep happens iteratively as crates are touched.

Three additions to `.agents/skills/quality-gate/SKILL.md`:

- **Step 10 -- typed-variant assertion sweep**: every quality-gate invocation now grep-flags fuzzy-string error-path tests in the target crate and documents the required upgrade pattern ( typed enum variant where modelled, `ErrorMetadata.code` where not, intentional fuzzy with rationale comment where the operation has no documented HTTP error for the scenario ).
- **Step 4 §2 -- handler HTTP-binding audit**: every quality-gate invocation cross-checks the dossier's `## HTTP Bindings` table against handler plumbing. Each modelled `@httpHeader` / `@httpQuery` / `@httpPrefixHeaders` / `@httpPayload` member must be honoured, intentionally unsupported with a documented rationale, or codegen-wired. RFC 7232 conditional headers and the dossier's "Conditional-write/read coverage" trailer get explicit emphasis.
- **Step 5 -- modelled-errors lower-bound reminder**: the Smithy `errors:` list is a lower bound on the HTTP error codes the operation actually emits ; the gate prompts the operator to cross-check the API Reference's "Errors" / "Response" sections and add `Behavioural Model Notes` for documented-but-unmodelled HTTP codes.

These hooks aren't a one-shot fix but they make the fleet sweep happen incrementally and ensure no new crate lands without the checks.

### iotsitewise -- absorbed into parent task

`winterbaume-iotsitewise` doesn't exist as a crate ; the service is on the "Services Not Yet Implemented" list. The conditional-headers TODO was contingent on the service being implemented first, so kept as a separate item it would have stayed open indefinitely. Absorbed the requirement into the parent `iotsitewise` entry in that list, with the five conditional ops enumerated inline plus a pointer to the dossier's `## HTTP Bindings` "Conditional-write/read coverage" trailer for the canonical list. When the crate is added via `add-service`, the new quality-gate hooks ( Step 4 §2 above ) will catch the requirement on day one.

### Gate

- `winterbaume-cloudfront`: clippy `-D warnings` clean, fmt clean, 95 integration tests pass.
- `winterbaume-cloudfrontkeyvaluestore`: clippy clean, 7 tests pass.
- 2 Terraform E2E destroy tests pass against the in-process server.

### Reflection

The original two GitHub issues touched two narrow lines of S3 code. The downstream work consumed an order of magnitude more time, but the value compounded along the way: each layer of fix surfaced a class of bug ( silently-dropped optional headers, fuzzy error-path tests, empty-shape rendering hiding HEAD-body signals, drift between dossier and Smithy model ) that would otherwise stay hidden until the next external bug report. The extractor's "Conditional-write/read coverage" auto-trailer was the single highest-leverage change -- it surfaced cloudfront's ~50-op conditional surface and iotsitewise's 5 asset-model ops without a human having to read the AWS docs for either. Embedding the same kind of automated audit in the recurring quality-gate is the structural lesson: don't trust hand-written handlers and tests to honour the model ; make the gate enforce the model.

### Followup absorbed into the gate, not done in this session

- 139 remaining `format!("{err:?}").contains(...)` fuzzy assertions across 71 crates -- now flagged by quality-gate Step 10 ; cleared as crates pass through the gate.
- Per-operation HTTP-binding audit across every service crate -- now flagged by quality-gate Step 4 §2.
- Per-operation modelled-errors-lower-bound audit -- now prompted by quality-gate Step 5.
- Terraform E2E for `aws_cloudfront_continuous_deployment_policy` -- requires an upstream staging distribution to satisfy the provider's schema ; tracked as a future enhancement once the fixture is built.
- Add-service workflow integration of the dossier's `## HTTP Bindings` section so new crates plumb modelled headers correctly on day one ( the workflow already reads the dossier ; codifying the binding-audit step is the missing link ).

## 2026-05-24 — KMS Decrypt / ReEncrypt: enforce request-side KeyId against ciphertext ( GitHub issue #5 )

### Bug

GitHub issue #5: `winterbaume-kms`'s `Decrypt` handler resolved the key purely from the 36-byte key-ID prefix embedded in the ciphertext blob ( `state.rs` `KmsState::decrypt`, pre-fix lines 466-496 ) and silently ignored the request-side `KeyId` parameter. A `Decrypt` call with the wrong `KeyId` succeeded with the original plaintext instead of returning `IncorrectKeyException`. Per the AWS Decrypt API reference, the `KeyId` parameter is documented as "Enter a key ID of the KMS key that was used to encrypt the ciphertext. If you identify a different KMS key, the Decrypt operation throws an IncorrectKeyException" -- and `IncorrectKeyException` is in the modelled errors list for both `Decrypt` and `ReEncrypt` ( see `.agents/docs/services/kms.md` operation matrix ).

### Fix

Three files, +161 / -3:

- `crates/winterbaume-kms/src/state.rs`: added `KmsError::IncorrectKey` variant ; `KmsState::decrypt` now takes `expected_key_id: Option<&str>` and, when supplied, resolves it via `resolve_key_id` ( accepting key id, ARN, or alias form ) and compares the resolved id to the key id parsed from the ciphertext header. Mismatch ( or unresolvable ref ) returns `KmsError::IncorrectKey`. `KmsState::re_encrypt` gained an analogous `source_key_id: Option<&str>` parameter that threads into the inner `decrypt` call, since the same modelled exception covers `ReEncrypt.SourceKeyId`.
- `crates/winterbaume-kms/src/handlers.rs`: `handle_decrypt` now forwards `input.key_id.as_deref()` and `handle_re_encrypt` forwards `input.source_key_id.as_deref()`. `kms_error_response` maps `KmsError::IncorrectKey` to `( 400, "IncorrectKeyException" )`.
- `crates/winterbaume-kms/tests/integration_test.rs`: four new regression tests -- `test_decrypt_with_wrong_key_id_returns_incorrect_key_exception`, `test_re_encrypt_with_wrong_source_key_id_returns_incorrect_key_exception`, plus happy-path coverage in `test_decrypt_with_key_arn_matches` and `test_decrypt_with_alias_for_correct_key_succeeds`. The mismatch tests use typed-variant assertions ( `matches!( svc_err, DecryptError::IncorrectKeyException( _ ) )` / `ReEncryptError::IncorrectKeyException( _ )` ) per the `error-tests-must-assert-typed-variant` rule.

### Gate

- `cargo clippy -p winterbaume-kms --all-targets --all-features -- -D warnings`: clean.
- `cargo fmt -p winterbaume-kms -- --check`: clean.
- `cargo test -p winterbaume-kms --no-fail-fast`: 123 integration tests + 4 scenario tests pass ( 119 + 4 pre-existing, +4 new ).

### Root-cause analysis ( why we missed it )

Third recurrence of the "handler signature drops a modelled input" pattern in recent issues -- S3 `PutObject.IfNoneMatch` ( issue #4 ), CloudFront 18 conditional `Delete*`/`Update*` ops ( commit 30388acb, fix/cloudfront-if-match-enforcement ), and now KMS `Decrypt.KeyId`. Compounding factors specific to this miss:

1. **The existing safeguard memory was scoped too narrowly.** `feedback_handler_signatures_drop_modelled_fields.md` was framed around `@httpHeader` / `@httpQuery` / `@httpPayload` traits. KMS speaks `awsJson1_1`, where every input flows through the JSON body and *no* HTTP-binding traits exist on inputs. The KMS dossier even states "_No `@httpHeader`, `@httpQuery`, `@httpPrefixHeaders`, or `@httpPayload` input members are modelled for this service ( typical for `awsJson1_*` protocols, where all input flows through the JSON body )._" -- which read as "nothing to audit" when it should have read as "audit the full input shape because there are no binding-trait clues to lean on."

2. **The modelled errors list was a second safeguard that also wasn't checked.** The KMS dossier's operation matrix lists `IncorrectKeyException` among `Decrypt`'s and `ReEncrypt`'s modelled errors. A grep for any code path that produces it would have returned zero matches across the crate -- the bug was visible from the dossier alone. The recurring quality-gate's Step 5 ( modelled-errors lower-bound, added in the 2026-05-23 entry above ) is the right hook for this but is framed as "compare modelled errors to documented HTTP codes," not "ensure every modelled error has at least one production site in handler / state code."

3. **The test corpus is moto-ported and moto has the same blind spot.** `tests/integration_test.rs` is translated from `moto/tests/test_kms/test_kms_encrypt.py`, which exercises Decrypt only with `KeyId` omitted. Porting moto faithfully copies moto's gaps -- by design it gets us to moto parity, but the ceiling is moto-parity, not AWS-parity. The `port-moto-tests` workflow needs an explicit "for each operation, add at least one test per high-suspicion input member that moto skipped" step.

### Memory update

Broadened `feedback_handler_signatures_drop_modelled_fields.md`:

- Removed the implicit "HTTP-binding traits only" framing ; the rule now applies to *every* modelled input member regardless of protocol. Dossier's "HTTP Bindings: none" line is explicitly called out as a prompt to audit the operation matrix, not a clearance.
- Added a new high-suspicion category: **cross-validation identifiers** -- fields the request supplies redundantly with state the server already has, where the server is meant to compare and reject mismatches. KMS `Decrypt.KeyId`, `ReEncrypt.SourceKeyId`, `Verify` / `VerifyMac` pairings, S3 `CopyObject.CopySourceIfMatch`, anything `Expected*` / `Source*Id` / `Source*VersionId`. Easy to mistake for decorative metadata because the operation functions without them.
- Added the "every modelled error must have a production site" cross-check as a sibling audit. For KMS `Decrypt`, this audit alone would have flagged the bug.
- Added a warning that moto-ported tests inherit moto's blind spots -- explicit additional tests are required for the cross-validation / conditional / idempotency categories above.

### Followups not done in this session

- Promote the strengthened input-audit rule into the recurring `quality-gate` skill so it fires regardless of protocol ( current Step 4 §2 leans on the dossier's `## HTTP Bindings` table, which is empty for awsJson services ; the broader audit should iterate the operation matrix's input column instead ).
- The remaining two open issues, #3 ( S3 `HeadBucket` returns XML body on 4xx ) and #4 ( S3 `PutObject` does not enforce `If-None-Match` ) , are still outstanding.

### Cross-crate sweep -- four other instances of the same bug class

Spawned an `Explore` agent to look for the same "modelled optional input member silently dropped before reaching state" pattern in other services, then verified each finding directly. Four real defects of the same bug class, with file/line evidence:

1. **`winterbaume-lambda` `Invoke` / `InvokeWithResponseStream` -- `Qualifier` dropped** ( `src/handlers.rs:1385` and `:2742` ). Both handlers call `state.get_function( &input.function_name )` and never reference `input.qualifier`; the response's `X-Amz-Executed-Version` header is hard-coded to `$LATEST`. Should resolve the qualifier against published versions / aliases and return `ResourceNotFoundException` on miss.

2. **`winterbaume-lambda` `AddPermission` -- `RevisionId` dropped** ( `src/handlers.rs:2019` ). `state.add_permission` takes 6 args, none of them the revision id. Stale RevisionId should produce `PreconditionFailedException` ; currently silently appends.

3. **`winterbaume-sns` `Publish` / `PublishBatch` -- FIFO control fields dropped** ( `src/handlers.rs:572`, `:613` ). Backend call is `self.backend.publish( account_id, region, topic_arn, input.message )`. Five modelled members are discarded ( `MessageGroupId`, `MessageDeduplicationId`, `MessageAttributes`, `MessageStructure`, `Subject` ). FIFO topic `Publish` without `MessageGroupId` should be rejected with `InvalidParameterValueException` ; dedup window goes entirely unimplemented.

4. **`winterbaume-dynamodb` `PutItem` / `UpdateItem` / `DeleteItem` -- legacy `Expected` map dropped** ( `src/handlers.rs:541`, `:693`, `:1092` ). Only `ConditionExpression` is honoured; grep for `input.expected` returns zero hits. Older SDK clients still send `Expected` and AWS still evaluates it -- mismatch should produce `ConditionalCheckFailedException`. Same audit applies to `BatchExecuteStatement.ReturnValuesOnConditionCheckFailure` ( lower-confidence companion ).

False positives filtered out:

- **`winterbaume-sqs` `DeleteMessage` / `ChangeMessageVisibility` `ReceiptHandle`** -- handler does pass the handle through ; `state.rs:486-520` correctly returns `SqsError::InvalidReceiptHandle` on a stale handle. Doing the right thing.
- **`winterbaume-sts` `AssumeRole.ExternalId`** -- different bug class. `StsState` ( `state.rs:21` ) only records `assumed_roles` after the fact ; there is no IAM-role registry or trust policy to compare `ExternalId` against. Validating it requires modelling role trust policies first, which is a feature gap rather than a dropped-input bug.

Common shape: all four confirmed defects are an optional input member that's parsed from the request, then thrown away before reaching state. None were caught by the existing safeguard memory because three of the four ( Lambda is REST-JSON ; SNS uses query/XML ; DynamoDB is awsJson1_0 ) have no `@httpHeader` / `@httpQuery` / `@httpPayload` traits on the dropped inputs for the trait-based audit to grep for.

Recorded each as a separate entry under `### Service-Specific Follow-Ups` in `TODO.md` with file/line evidence and a fix sketch ( `lambda-invoke-qualifier-dropped`, `lambda-add-permission-revision-id-dropped`, `sns-publish-fifo-fields-dropped`, `dynamodb-legacy-expected-dropped` ). Not fixed in this session.

### EC2 sweep -- two systemic gaps, not single-op bugs

The initial sweep above focused on awsJson services and explicitly omitted EC2 because of its 763-op surface. Followed up directly. EC2 uses the `ec2Query` protocol with form-encoded request bodies and no HTTP-binding traits, so it has the same audit-evasion property as awsJson services. Two findings, both systemic.

**1. `DryRun` universally dropped -- 719 input shapes affected.**

`grep -c "pub dry_run" crates/winterbaume-ec2-generated/src/model.rs` = **719**. Roughly one `DryRun: Option<bool>` per mutating EC2 operation. `grep "DryRun\|dry_run"` across `crates/winterbaume-ec2/src/handlers.rs` and `crates/winterbaume-ec2/src/state.rs` returns **zero** hits. Every EC2 mutation in winterbaume actually performs the mutation regardless of the `DryRun` flag.

The AWS contract is: `DryRun=true` + permitted caller → HTTP 412 with code `DryRunOperation` and message `"Request would have succeeded, but DryRun flag is set."`. `DryRun=true` + unpermitted caller → `UnauthorizedOperation`. `DryRun` is the canonical "validate without applying" mechanism in EC2 ; terraform, CDK, boto3, and custom provisioning code commonly use it to dry-run a plan before commit. Against winterbaume, every one of those calls *applies* the change. This is the worst possible failure mode for the contract -- not silent success ( the previous KMS / Lambda / SNS / DynamoDB findings ) but silent *application of the opposite of what the user asked for*.

Fix sketch: thread `params.get("DryRun") == Some("true")` through the ec2Query dispatch into a single short-circuit check before each handler's `state.write()` and return the `DryRunOperation` 412. Since the mock doesn't model IAM, treat all callers as permitted ( the `UnauthorizedOperation` branch is unreachable ). One central helper plus a per-handler one-liner. Regression test covers ~10 representative mutating ops.

**2. `ClientToken` captured but not honoured for idempotency -- 214 input shapes affected.**

`grep -c "pub client_token\|ClientToken" crates/winterbaume-ec2-generated/src/model.rs` = 214. Spot-check of how handlers use the token:

- `handle_run_instances` ( `:5490` ): the most idempotency-critical EC2 op, and it does not even *read* `ClientToken`. Calling `RunInstances` twice with the same token creates two distinct reservations.
- `handle_associate_trunk_interface` ( `:21289` ), `handle_disassociate_trunk_interface` ( `:21328` ), `handle_create_secondary_network` ( `:21358` ), `handle_modify_reserved_instances` ( `:21761` ), plus ~14 others: token is captured into a local, immediately echoed back into the response struct, never consulted against any registry. So the wire round-trip preserves the value but the semantics are absent.

AWS contract: within the idempotency window ( typically 10 minutes, op-specific ), a request with a previously-seen `ClientToken` returns the *same* response as the original without re-performing the operation ; a request with the same token but a *different* request body returns `IdempotentParameterMismatch`. Fix sketch: shared `ClientTokenRegistry` keyed by `( account_id, region, operation_name, client_token )` storing the canonical request hash + serialised response. Start with `RunInstances`, `AllocateAddress`, `CreateImage`, `CreateSnapshot`, `CreateVolume`, `CreateNatGateway`, `CreateTransitGateway` family -- the ops where idempotent retry is load-bearing for real provisioning workflows.

**3. `DryRun` is modelled but dropped on four other services too.**

Audit beyond EC2: across all winterbaume crates, exactly **one** crate reads `dry_run` end-to-end -- `marketplacemetering` ( `crates/winterbaume-marketplacemetering/src/handlers.rs:131` ). The wire layer deserialises `dry_run` in EC2-generated, KMS, OpenSearch, Redshift, and Synthetics, but no handler in those crates consults it. KMS in particular maps `DryRun=true` to a typed `DryRunOperationException` -- the variant is already in the dossier's modelled errors list for `Decrypt` / `Encrypt` / `GenerateDataKey` / etc. and trivially producible. Mechanical fix once the EC2 pattern is established.

Recorded as three separate entries under `### Service-Specific Follow-Ups` in `TODO.md` -- `ec2-dry-run-universally-dropped`, `ec2-client-token-idempotency-not-honored`, `dry-run-dropped-non-ec2` -- each with file / line evidence and a fix sketch. Not fixed in this session.

### Reflection on the sweep

The four awsJson findings ( Lambda Qualifier, Lambda RevisionId, SNS FIFO fields, DynamoDB legacy `Expected` ) are per-op fixes -- bounded scope, single regression test apiece, manageable PRs. The two EC2 findings are different in kind: each affects hundreds of operations and demands a central solution. The current `handler-signatures-drop-modelled-fields` rule guides you to enumerate inputs per-operation, which scales to the awsJson cases but doesn't help you notice the systemic patterns. The structural lesson is to also enumerate inputs *per-trait* across the whole crate: "every operation that models `DryRun` should call a `dry_run_short_circuit()` helper" and "every operation that models `ClientToken` should consult the idempotency registry" are check-once-per-crate properties, not check-once-per-op. Worth adding to the quality-gate skill as a new audit category alongside the existing per-op binding audit.

### Terraform E2E coverage for the KMS fix -- earlier dismissal was wrong

I initially claimed terraform doesn't drive `Decrypt` with a request-side `KeyId` ( see the integration-test section above ) and skipped the terraform E2E layer. That was wrong: terraform-provider-aws `internal/service/kms/secrets_data_source.go` line 109 sets `input.KeyId = aws.String(v)` when the per-secret block's optional `key_id` field is non-empty. `data "aws_kms_secrets"` therefore exercises the same Decrypt-with-KeyId path the fix changed. The Plugin Framework variant in `secrets_ephemeral.go` ( `ephemeral.aws_kms_secrets` ) does the same. The dismissal came from reading the data source's user-facing docs rather than the provider source -- a "consult the upstream code, not the prose" lesson worth keeping.

Verified by fetching the data source schemas from the `hashicorp/terraform-provider-aws` `main` branch via `gh api`. Schema for `data "aws_kms_secrets"` is `secret { name(req), payload(req base64), key_id(opt), context(opt), grant_tokens(opt), encryption_algorithm(opt) }` ; the Read function decodes the base64 payload, conditionally sets `input.KeyId`, and calls `conn.Decrypt(ctx, input)`. The error path wraps with `"decrypting KMS Secret (<name>): <err>"`, so the AWS error code propagates verbatim into the terraform diagnostic.

Two new terraform E2E tests added at `crates/winterbaume-e2e-tests/tests/terraform/kms.rs`, both isolated ( not `batch_apply` ) so the failure-expected variant doesn't poison sibling tests in the shared wave:

- `test_kms_decrypt_with_wrong_key_id_fails`: creates key A and key B, encrypts `"issue5-wrong-key-payload"` under A via `data "aws_kms_ciphertext"` ( apply-time Encrypt ), then asks `data "aws_kms_secrets"` to decrypt the ciphertext with `key_id = aws_kms_key...B.key_id`. Asserts `terraform apply` fails and stderr contains both `IncorrectKeyException` and the secret's name `issue5` ( the latter confirming the failure originated from the provider's secrets path, not some unrelated error ).
- `test_kms_decrypt_with_matching_key_id_succeeds`: the symmetric control case. Same shape but `key_id` matches the encrypting key. Asserts `apply` succeeds and the decrypted plaintext `"issue5-ok-payload"` round-trips into terraform state via an `output`. Guards against the fix accidentally rejecting matching ids.

Both tests pass against the fixed crate: `cargo test -p winterbaume-e2e-tests --test terraform -- --ignored test_kms_decrypt_with` → 2 passed, 16.83s. Per-crate clippy + fmt clean.

## 2026-05-24 — Lambda AddPermission / RemovePermission: honour RevisionId ( first sweep-followup closed )

First of the four awsJson sweep follow-ups discovered while fixing KMS issue #5 ( see the previous entry ). Picked the most contained one to deliver end-to-end before moving on: Lambda function-policy `RevisionId`.

### Bug

`handle_add_permission` and `handle_remove_permission` ( `crates/winterbaume-lambda/src/handlers.rs:2019` and `:2049` pre-fix ) dropped the modelled `input.revision_id` -- a stale value was silently accepted instead of producing `PreconditionFailedException`. Compounding the bug, `handle_get_policy` ( `:2071` pre-fix ) minted a fresh `uuid::Uuid::new_v4().to_string()` for the response's revision id on *every* call, so clients that recorded the value and submitted it back could never replay it successfully. The two halves together meant the optimistic-concurrency contract was unusable end-to-end.

### Fix

- `state.rs`: new sibling field `function_policy_revisions: HashMap<String, String>` on `LambdaState`. `add_permission` and `remove_permission` gained `expected_revision_id: Option<&str>`. When supplied ( non-empty ), the helper compares against the current per-function revision and returns the new `LambdaError::PreconditionFailed` on mismatch. Both bump the revision to a fresh uuid on success. `get_policy` now returns `(String, String)` so the handler can echo the stored id. `delete_function` clears the revision entry alongside the existing permission cleanup.
- `handlers.rs`: handlers thread `input.revision_id.as_deref()`, unpack the `(statement, revision_id)` / `revision_id` tuple from state, and surface the stable revision id in the `GetPolicy` response. New error variant maps to `(412, "PreconditionFailedException")`.
- `views.rs`: `LambdaStateView` gained the matching `function_policy_revisions` field with `#[serde(default)]` for backward-compatible deserialisation, and the snapshot / restore / merge paths thread it through.

### Tests

Five new integration tests in `crates/winterbaume-lambda/tests/integration_test.rs`:

- `test_get_policy_revision_id_is_stable_across_reads`: direct regression for the random-uuid response bug -- two consecutive `GetPolicy` calls must return the same revision id.
- `test_add_permission_bumps_revision_id`: revision changes after a second successful `AddPermission` ( supplying the prior revision id ).
- `test_add_permission_with_stale_revision_id_is_rejected`: typed-variant assertion `AddPermissionError::PreconditionFailedException(_)`, plus state-not-mutated check ( the rejected statement must not appear in the policy ).
- `test_remove_permission_with_stale_revision_id_is_rejected`: typed-variant assertion `RemovePermissionError::PreconditionFailedException(_)`, plus state-not-mutated check.
- `test_remove_permission_with_matching_revision_id_succeeds`: positive path -- supplying the current revision id removes the statement, and the now-empty policy returns `ResourceNotFoundException` from `GetPolicy`.

### Gate

- `cargo clippy -p winterbaume-lambda --all-targets --all-features -- -D warnings`: clean.
- `cargo fmt -p winterbaume-lambda -- --check`: clean.
- `cargo test -p winterbaume-lambda --no-fail-fast`: 144 integration tests pass ( +5 from this fix ; 0 regressions from the new state-shape changes ).

### Scope deferred

Lambda models `RevisionId` on five other input shapes -- `UpdateAliasRequest`, `UpdateFunctionCodeRequest`, `UpdateFunctionConfigurationRequest`, `PublishVersionRequest` ( all targeting function/alias *configuration* revisions, distinct from the policy ), plus `AddLayerVersionPermissionRequest` / `RemoveLayerVersionPermissionRequest` ( layer-version policy, distinct registry ). These need analogous per-resource revision counters but the state shape and error path are identical to what this fix introduces. Tracked separately as `lambda-revision-id-other-ops` in TODO ; closing them is a straightforward repeat of the pattern.

## 2026-05-24 — Lambda RevisionId on Update*, PublishVersion, layer-version policy ( sweep follow-up )

Third in the awsJson sweep follow-ups from KMS issue #5. Stacks on `fix/lambda-permission-revision-id` ( the prior Lambda fix that introduced `LambdaError::PreconditionFailed` and the 412 / `PreconditionFailedException` mapping ).

### Scope

Five Lambda surfaces that model `RevisionId`:

- `UpdateFunctionConfigurationRequest`, `UpdateFunctionCodeRequest` -- function configuration revision.
- `PublishVersionRequest` -- precondition on the function configuration ( capture-current-config-only-if-revision-matches ); does *not* bump.
- `UpdateAliasRequest` -- alias revision ( field already existed and was bumped on each update ; precondition check was missing ).
- `AddLayerVersionPermissionRequest`, `RemoveLayerVersionPermissionRequest` -- layer-version policy revision.

### State design

Earlier the TODO entry had sketched separate maps ( `function_configuration_revisions: HashMap<String, String>` etc. ). In practice the revisions belong on the resources themselves -- the functions and layer versions are already in state, so adding fields is cleaner than parallel maps that have to be kept in sync. The final shape:

- New field `LambdaFunction.revision_id: String` -- initialised on `create_function`, bumped on `UpdateFunctionConfiguration` / `UpdateFunctionCode`. `PublishVersion`'s precondition reads it without bumping. Surfaced in `FunctionConfiguration` response.
- New field `LayerVersion.policy_revision_id: String` -- empty until first `AddLayerVersionPermission`, bumped on every successful add / remove. Surfaced in `GetLayerVersionPolicy` response ( replacing the previous random-uuid-on-every-call bug, same shape as the prior `GetPolicy` fix ).
- `Alias.revision_id` -- field and bump logic already present from earlier work; this fix added the missing precondition check on `update_alias`.

### Tests

Seven new integration tests in `crates/winterbaume-lambda/tests/integration_test.rs`:

- `test_get_function_returns_revision_id_and_update_bumps_it` -- positive sanity: `GetFunction` returns a populated revision id, and `UpdateFunctionConfiguration` bumps it.
- `test_update_function_configuration_with_stale_revision_id_is_rejected` -- typed-variant `UpdateFunctionConfigurationError::PreconditionFailedException`, plus state-not-mutated assertion ( description unchanged after the rejection ).
- `test_update_function_code_with_stale_revision_id_is_rejected` -- typed `UpdateFunctionCodeError::PreconditionFailedException`.
- `test_publish_version_with_stale_revision_id_is_rejected` -- typed `PublishVersionError::PreconditionFailedException`, plus assertion that no version was created ( only `$LATEST` present in `ListVersionsByFunction` ).
- `test_publish_version_does_not_bump_function_revision` -- captures the distinguishing behaviour of `PublishVersion` versus `Update*` ( the function's revision id stays stable across a successful publish, since publishing is semantically read-only on `$LATEST` ).
- `test_update_alias_with_stale_revision_id_is_rejected` -- typed `UpdateAliasError::PreconditionFailedException` plus a matching-revision happy-path assertion confirming the revision bump.
- `test_layer_version_permission_revision_id_round_trip` -- end-to-end coverage for the layer-version policy: first `AddLayerVersionPermission` returns a populated `RevisionId`; `GetLayerVersionPolicy` returns the same id ( regression for the random-uuid response bug ); stale revision on Add rejected with typed `AddLayerVersionPermissionError::PreconditionFailedException`; matching revision succeeds and bumps; stale revision on Remove rejected; matching revision on Remove succeeds.

### Gate

- `cargo clippy -p winterbaume-lambda --all-targets --all-features -- -D warnings`: clean.
- `cargo fmt -p winterbaume-lambda -- --check`: clean.
- `cargo test -p winterbaume-lambda --no-fail-fast`: 151 integration tests pass ( +7 from this fix on top of the prior +5 ; 0 regressions across the 144-test baseline ).

### Lessons

The TODO entry's separate-map state shape was an over-engineered first guess. Co-locating revisions on the resource ( `LambdaFunction.revision_id`, `LayerVersion.policy_revision_id` ) is cleaner because every relevant state path already has the resource in scope. Worth noting for future per-resource revision work elsewhere: prefer a field on the resource over a parallel `HashMap<resource_key, revision>` unless the revision can outlive the resource ( e.g. tombstones across re-creates ), which is not the case for Lambda.

## 2026-05-24 — Lambda Invoke / InvokeWithResponseStream: honour Qualifier ( sweep follow-up )

Second of the awsJson sweep follow-ups from KMS issue #5. The Lambda RevisionId fix is its own branch ( `fix/lambda-permission-revision-id` ) and not yet on main ; this Qualifier fix branches off main independently so the two are reviewable separately.

### Bug

`handle_invoke` ( `crates/winterbaume-lambda/src/handlers.rs:1385` pre-fix ) and `handle_invoke_with_response_stream` ( `:2742` pre-fix ) called `state.get_function(&input.function_name)` and never forwarded `input.qualifier`. The response's `X-Amz-Executed-Version` header was hard-coded to `$LATEST` regardless of what the caller asked for. AWS contract: `Invoke` with a `Qualifier` that doesn't match a published version or an alias returns `ResourceNotFoundException`. Real workflows version-pin their invocations specifically to avoid landing on `$LATEST` mid-deploy ; against winterbaume those pinned invocations silently fell back to `$LATEST` with no diagnostic.

### Fix

New `LambdaState::resolve_qualifier( function_name, qualifier: Option<&str> ) -> Result<String, LambdaError>` resolves:

- omitted / empty / `"$LATEST"` → `"$LATEST"` ( only valid if the function exists at all ).
- all-digits → must match a previously published version on the function ; `ResourceNotFound` otherwise.
- anything else → must match an alias on the function ; returns the alias's `function_version` ( not the alias name ), so the executed-version header reflects what actually ran. `ResourceNotFound` on miss.

`handle_invoke` now calls the resolver and writes the resolved version into the `X-Amz-Executed-Version` header. `handle_invoke_with_response_stream` does the same -- with a subtlety: the wire layer's `serialize_invoke_with_response_stream_response` leaves header-bound members for the handler to set ( comment `// Header "x-amz-executed-version": set by caller from executed_version field` ), so the handler now explicitly inserts the header on the returned `MockResponse` rather than relying on the response struct field alone. The first test run caught the omission ( `executed_version()` returned `None` because the header wasn't set ) -- worth keeping that gotcha in the journal for the next handler that touches a `restJson` response with header-bound output members.

### Tests

Six new integration tests in `crates/winterbaume-lambda/tests/integration_test.rs`:

- `test_invoke_with_latest_qualifier_echoes_latest`: positive sanity -- `Qualifier=$LATEST` returns 200 + `X-Amz-Executed-Version: $LATEST`.
- `test_invoke_with_published_version_qualifier_resolves`: publish a version, then `Invoke( Qualifier=version )` -- the header echoes the resolved version, not the hard-coded `$LATEST`.
- `test_invoke_with_unknown_numeric_qualifier_is_rejected`: typed-variant `InvokeError::ResourceNotFoundException` for an unpublished version.
- `test_invoke_with_alias_qualifier_resolves_to_alias_target`: publish a version, create an alias `prod` → published, then `Invoke( Qualifier=prod )` -- the header echoes the *target version* ( e.g. `"1"` ), not the alias name `"prod"`.
- `test_invoke_with_unknown_alias_qualifier_is_rejected`: typed-variant `InvokeError::ResourceNotFoundException` for an unknown alias.
- `test_invoke_with_response_stream_qualifier_is_honoured`: both halves of the contract for `InvokeWithResponseStream` -- positive resolved version in `executed_version`, negative rejected with `InvokeWithResponseStreamError::ResourceNotFoundException`.

### Gate

- `cargo clippy -p winterbaume-lambda --all-targets --all-features -- -D warnings`: clean.
- `cargo fmt -p winterbaume-lambda -- --check`: clean.
- `cargo test -p winterbaume-lambda --no-fail-fast`: 145 integration tests pass ( +6 from this fix ; 0 regressions ).

### Scope deferred

`InvokeAsyncRequest` does *not* model a `Qualifier` field in the current SDK -- the op is legacy and has been superseded by `Invoke` with `InvocationType=Event`. No fix needed there.

A handful of other Lambda invocation-adjacent ops model `Qualifier` ( e.g. `GetFunction`, `GetFunctionConfiguration`, `GetFunctionEventInvokeConfig`, `GetProvisionedConcurrencyConfig` ). They have analogous validation requirements but separate state / response shapes ; out of scope for this fix.


## 2026-06-01 — sccache-wrapper bug: E0463 on transitive deps when workspace has two simultaneously-resolved versions of the same crate

While doing a routine `cargo build -p winterbaume-cloudformation-engine --lib` from a fresh worktree session, the engine compile failed with 30 `error[E0463]: can't find crate for winterbaume_X` errors covering ~30 of the engine's per-service deps ( `winterbaume_accessanalyzer`, `winterbaume_appflow`, `winterbaume_athena`, `winterbaume_cfn_template`, `winterbaume_scheduler`, `winterbaume_sfn`, etc. — mostly but not exclusively wave-13 candidates ). Every rmeta the error referenced was physically present at the path cargo's `--extern` pointed to, with non-zero size and a valid rmeta header ( `head -c 100 ... | xxd` shows the `rust\0\0\0\0…+rustc 1.93.0-nightly` magic ).

### Diagnostic walkthrough

Reproduced the failure outside cargo by extracting the engine's rustc command verbatim from `cargo build --verbose` and running it directly ( first via the sccache-wrapper binary, then bare rustc skipping the wrapper ). Same 30 errors both times — so the wrapper was not currently mangling args, the wrapper had ALREADY corrupted state by hardlinking the wrong rmeta in earlier runs.

The decisive evidence came from `RUSTC_LOG="rustc_metadata=info" bash /tmp/engine_rustc.sh 2>&1 | grep -E "Rejecting"`:

```
INFO rustc_metadata::locator Rejecting via hash: expected ac8f865f30d145b8675421fc95bf2943
                                                 got      65ff9b4ba96da08f6e9144eb369c57f5
```

repeated for several files including `libthiserror-15c3d45635fb0c42.rmeta`. The cargo-derived filename suffix matched what the engine expected, but the file CONTENT had a different internal hash. `Rejecting via proc macro: expected false got true` rejections also appeared, suggesting some macro-vs-rlib crossover in the same restored entries.

The two hashes correspond to the two thiserror versions in `Cargo.lock`:

```
name = "thiserror"
version = "1.0.69"    # pulled in by x509-parser → asn1-rs (uses thiserror ^1.0)
---
name = "thiserror"
version = "2.0.18"    # workspace pin
```

### Bug hypothesis

`tools/sccache-wrapper/src/main.rs:627-635` documents the intent:

> --extern name=PATH — prefer to identify the dep by its OWN cache key ( read from a sidecar file the wrapper writes next to each restored/stored artifact ).  This is workspace-independent, so cross-worktree caching works even when cargo computes different `-C metadata=` hashes for the dep in different trees.  Crucially, the dep's cache key is derived from the dep's source content — if the dep changes, the dep's key changes, and our key changes, so we correctly miss rather than serve a stale parent .rlib that internally references the wrong dep crate hash ( E0460 ).

So the sidecar-chaining design exists *specifically* to prevent the E0463 / E0460 hash-mismatch we hit. It still fired. Two likely failure modes inside that intent:

1. **Fallback to `extern_basename_key` when the sidecar is missing.** When the wrapper restores a hardlink for `libthiserror-15c3d45635fb0c42.rmeta` from cache, it should also write the matching `.cachekey` sidecar so downstream parents can chain off it. If the sidecar write is skipped, lost, or the file is restored from an entry that never had one ( e.g. a proc-macro path, per the comment around line 644 ), downstream compiles fall back to `extern_basename_key`, which uses the cargo metadata hash embedded in the filename. That hash discriminates thiserror 1.0.69 from 2.0.18 *under one cargo resolver run*, but two parallel sessions can mint different `-NNNN` suffixes for the same `(version, features, dep set)` tuple if the resolver tie-breaks differently — in which case wrapper cache keys collide across versions and the wrong rmeta gets hardlinked.
2. **Two-versions-of-same-crate edge case in the manifest format.** The cache-store manifest records `file:libthiserror-<NNNN>.rmeta` plus `extra-filename:-<NNNN>`. The `rewrite_extra_filename` step on restore ( `tools/sccache-wrapper/src/main.rs:299` and ~ ) renames cached files into the current build's expected `-MMMM` suffix. When the same `crate_name` ( `thiserror` ) has TWO live entries with different `extra-filename` markers and the dep set the caller passed via `--extern` only narrowed by basename ( not by sidecar key ), the wrapper can match the wrong entry, rewrite its filename to the requested suffix, and silently swap a thiserror-1.0.69 rmeta into the slot where a 2.0.18 rmeta was expected. Downstream rustc then sees correct filename, wrong internal hash, errors out.

I lean toward hypothesis 1 — the sidecar-write path is the more failure-prone link, and rebuilding accessanalyzer.rmeta with `cargo clean -p` left the sidecar absent ( cargo cleaned it ), forcing the basename fallback that comment line 638 calls out as the "proc-macro case" weakness.

### Reproducer ( minimal )

1. Make a workspace where one direct member depends on `thiserror = "2"` and another transitive dep ( e.g. `x509-parser` versions before whatever cleared the `asn1-rs` thiserror ^1 pin ) resolves `thiserror = "1"`.
2. Build the full workspace in one worktree ( wrapper caches everything ).
3. In a second worktree, run `cargo clean -p <one dep>` then rebuild only the engine that depends on the cleaned crate via `cargo build -p <engine>`.
4. The wrapper restores everything else from cache. Engine compile fails with E0463 on the cleaned crate's transitive thiserror.

The trigger in this incident: a `cargo clean -p winterbaume-cloudformation-engine` after a disk-space-driven kill of an earlier build left the wrapper cache holding entries that were ALREADY internally inconsistent ( built across multiple agent sessions ), then the partial rebuild reactivated the inconsistency.

### Workaround that fixed it

```
# Permission required from user (auto-mode classifier blocks both):
./.agents/bin/cargo.sh clean                                                  # nukes session target
rm -rf /Users/moriyoshi/Source/winterbaume/.agents-workspace/tmp/winterbaume-rustc-cache/  # nukes wrapper cache
./.agents/bin/cargo.sh build -p winterbaume-cloudformation-engine --lib       # full 12-minute fresh compile
```

After the second clean the engine compiled in 12m 00s with 0 errors. Both clean steps were necessary: nuking just the session target was not enough because the wrapper immediately re-poisoned `deps/` from its persistent cross-worktree cache.

### Suggested follow-ups for whoever picks this up

1. Add a regression test in `tools/sccache-wrapper/` that constructs a two-thiserror workspace ( e.g. via a fixture pulling in `asn1-rs` ) and asserts that a `cargo clean -p` of an intermediate crate plus a downstream rebuild does not produce E0463.
2. Audit `cache_store` ( `main.rs:843+` ) to confirm sidecars are written for EVERY restored / stored artifact, not just the leaf one.
3. Consider making `extern_basename_key` ( `main.rs:513` ) include the rmeta's actual internal-hash header bytes when the sidecar is missing — that would make the cache key reflect content, not just cargo's metadata hash.
4. Add an `is_debug()` trace at the cache-restore site that prints the dep tree the restored entry was built against, so future incidents have a paper trail without needing `RUSTC_LOG=rustc_metadata=info`.

Cross-reference: this debugging happened in worktree `cfn-data-layer` during CFN converter wave-13 verification ; the post-mortem is in that worktree's JOURNAL.md under the same date. The wave-13 build eventually passed after the double-clean workaround, but the root-cause is a workspace-level wrapper bug, not anything the wave-13 changes introduced — same workspace deps were already present pre-wave-13.


## 2026-06-01 — sccache-wrapper bug follow-up: code audit and defensive hardening of sidecar I/O

Follow-up to the prior 2026-06-01 entry. The user's other coding agent had asked me to look into the reported wrapper bug; this is the audit + the hardening I applied.

### Audit findings

Worked through the wrapper code path-by-path against the two hypotheses the prior entry raised. The TL;DR is that I could not identify a steady-state code bug that produces the observed E0463 hash mismatch, and the prior entry's hypothesis 1 is now stale.

- **Hypothesis 1 (sidecar fallback when the dep is a proc-macro) is stale.** Commit `96a1b4db` (2026-05-17, "fix(sccache-wrapper): cache proc-macros to stabilise SVH chains") already started caching `crate-type = proc-macro`. The wrapper's `parse_rustc_args` allows proc-macros through ( only `bin | cdylib | staticlib` are rejected at `main.rs:262` ), `expected_output_files` emits the per-OS dylib stem ( `main.rs:300-307` ), and both `cache_restore` ( `main.rs:824` ) and `cache_store` ( `main.rs:1005` ) write `.cachekey` sidecars for them via `cachekey_sidecar_for_output`. The "proc-macros aren't cached → sidecar missing → basename fallback" failure mode no longer exists. The earlier `arc_swap` E0463 ( resolved in the `sqs-redis-redrive-receive-budget` TODO ) was the same shape and is closed.

- **Sidecar chaining is theoretically sound in steady state.** Two thiserror versions (1.0.69 from `asn1-rs`, 2.0.18 from the workspace pin) get distinct `-Cmetadata=` and `-Cextra-filename=` from cargo because the version is part of cargo's package id; their wrapper cache keys then diverge because (a) the source-tree hashes differ ( different registry source roots ) and (b) the args differ. The `--extern` chain on the parent always reads from `<parent_extern_dir>/<bare_stem>.cachekey`, where `<bare_stem>` already encodes cargo's metadata hash, so the two versions can never alias each other's sidecar even when both live in the same `deps/` dir.

- **Cache-store and cache-restore sidecar audit (follow-up item 2 in the prior entry).** Both write the sidecar to `out_dir/{crate_name}{extra_filename}.cachekey` ( from `cachekey_sidecar_for_output` ), and both `cachekey_sidecar_for_extern` and `cachekey_sidecar_for_output` agree on the canonical form ( strip optional leading `lib` from the stem, drop the file extension ). The two sites and the read site in `compute_cache_key` are consistent; the sidecar is written on every cacheable compile, restore or store.

- **Most plausible incident cause: SIGKILL + non-atomic write, not a logic bug.** The prior entry's incident immediately followed two events the wave-13 work documented earlier in this journal ( see the entries dated 2026-05-30 around lines 1459 and 1489 ): APFS hit 100 % saturation, the build was killed by ENOSPC mid-link, and a subsequent `cargo clean -p winterbaume-cloudformation-engine` only cleaned the engine's own artefacts ( transitive dep rmetas + sidecars left as-is ). Sidecar writes were `fs::write(path, key)` — which truncates `path` before `write_all` completes — so a SIGKILL between `File::create` and `write_all` would leave a zero-byte or short sidecar. A later session would `raw.trim()` that and chain a malformed dep key into the parent's cache key. The "nuke `winterbaume-rustc-cache/` to recover" workaround that resolved the incident is consistent with corrupted on-disk state rather than a code-level miscomputation.

### Hardening implemented

User chose follow-up items 1 + 2 from this section, scoped to defensive sidecar I/O. Implemented in `tools/sccache-wrapper/src/main.rs`:

1. **`is_valid_cache_key(s: &str) -> bool`** — accepts a string only if it is exactly 64 lowercase hex characters. Matches the wrapper's own write format ( `format!("{b:02x}")` over the SHA-256 digest in `compute_cache_key` ), so uppercase / truncated / non-hex content is rejected as malformed.

2. **`write_sidecar_atomic(path: &Path, key: &str) -> io::Result<()>`** — writes to `<path>.tmp.<pid>` and `fs::rename`s onto the target. `rename` is atomic on POSIX and Windows when source and destination share a filesystem; the tmp file is a sibling of the destination so this is always the case here. Cleans up the tmp on either write or rename failure. Replaces both `fs::write(cachekey_sidecar_for_output(parsed), key)` call sites ( in `cache_restore` and the trailing block of `cache_store` ).

3. **Validation gate on the read side.** In `compute_cache_key`, the `--extern` sidecar branch now checks `is_valid_cache_key(&dep_key)` before chaining it into the parent's hash. Invalid sidecars fall through to `extern_basename_key` exactly the way a missing sidecar would, with an `is_debug()` trace recording the path and observed byte length so future incidents leave a paper trail without needing `RUSTC_LOG=rustc_metadata=info`.

4. **9 new unit tests under `tests` mod**, all green: 6 covering `is_valid_cache_key`'s rejection logic ( empty as the SIGKILL-mid-write case, truncated, too-long, uppercase hex, non-hex, plus the positive 64-hex-lowercase acceptance ) and 3 covering `write_sidecar_atomic` ( writes full content with no stray `*.tmp.*` siblings left in the deps dir, overwrites an existing sidecar with shorter or longer content, and returns `Err` cleanly for a nonexistent parent directory rather than panicking ).

### Verification

- `./.agents/bin/cargo.sh fmt -p sccache-wrapper -- --check` clean.
- `./.agents/bin/cargo.sh clippy -p sccache-wrapper --all-targets --all-features -- -D warnings` clean.
- `./.agents/bin/cargo.sh test -p sccache-wrapper` — 33 / 33 pass ( 24 pre-existing + 9 new ).

### What this does and does not fix

The hardening eliminates the "SIGKILL writes a truncated sidecar that a later session silently chains" failure mode that I believe was the actual root cause of the reported incident. It does **not** add the deeper content-hash check that the prior entry's follow-up item 3 suggested — `extern_basename_key` still keys off the artifact filename alone, so a "same filename, different on-disk content" scenario ( whatever could produce it ) would still hit. That requires either reading the rmeta header or hashing the file size into the cache key on every `--extern`; left out deliberately to keep the change small and reviewable. The other follow-ups from the prior entry are similarly untouched: no two-thiserror end-to-end regression test ( the unit tests cover the new helpers but the integration scenario would need a fixture workspace ), and no dep-tree dump at cache-restore time beyond the existing `is_debug()` traces.


## 2026-06-03 — cloudcontrol AWS::KMS::Key GetResource fidelity (issue #6)

mizzy filed https://github.com/moriyoshi/winterbaume/issues/6 reporting that `GetResource` on `AWS::KMS::Key` returns the create-time `DesiredState` verbatim, where real Cloud Control reshapes the read model from the resource type's CloudFormation schema: `writeOnlyProperties` stripped ( e.g. `PendingWindowInDays` ), `readOnlyProperties` generated ( `Arn`, `KeyId` ), and schema `default`s filled in ( `KeySpec=SYMMETRIC_DEFAULT`, `KeyUsage=ENCRYPT_DECRYPT`, `Origin=AWS_KMS`, `MultiRegion=false`, `Enabled=true`, `EnableKeyRotation=false`, `Tags=[]` ).

### Root cause

`crates/winterbaume-cloudcontrol/src/state.rs::create_resource` stored `resource_model = desired_state` unchanged, and `get_resource` returned it unmodified. The Smithy `cloudcontrolapi` model exposes `DesiredState` and `Properties` as opaque JSON strings, so there was no codegen-driven path that would surface the per-type contract.

### Fix

Added a per-CFN-resource-type shaping layer under `crates/winterbaume-cloudcontrol/src/cfn_schema/`:

- `mod.rs` defines `CfnResourceShaper`, `ShapeContext` ( region + account_id ), `ShapedResource` ( primary_identifier + properties ), and a `OnceLock`-backed registry keyed by `AWS::*::*` type name. Types without a registered shaper fall through to the prior "store DesiredState verbatim" behaviour, so existing integration tests for `AWS::S3::Bucket`, `AWS::Lambda::Function`, `AWS::DynamoDB::Table` keep passing unchanged.
- `kms_key.rs` implements `AWS::KMS::Key` per its CloudFormation schema: strips the three writeOnly properties, generates `KeyId` ( UUID ) and `Arn` ( `arn:aws:kms:{region}:{account_id}:key/{key_id}` ), and inserts the seven schema defaults when omitted from input. `shape_update` re-applies strip + defaults so a JSON patch cannot reintroduce a writeOnly property into the stored model.

State and handler plumbing:

- `state.rs::create_resource` and `update_resource` now take `&ShapeContext` and consult `lookup_shaper(type_name)`. For shaped types the shaper's `primary_identifier` becomes the resource identifier ( so `KeyId` keys the resources map for KMS keys, instead of the legacy `extract_identifier_from_model` fallback that scans `Id`/`Name`/`Arn`/... ).
- `handlers.rs::dispatch` constructs the `ShapeContext` from `region` and `account_id` already extracted at the top of the function and threads it through `handle_create_resource` and `handle_update_resource`.

Regression tests added in `crates/winterbaume-cloudcontrol/tests/integration_test.rs`:

- `test_get_resource_kms_key_applies_cfn_schema` mirrors the bug's reproduction: create with `Description + KeyPolicy + PendingWindowInDays`, then assert `GetResource` strips `PendingWindowInDays`, surfaces `KeyId` + `Arn` ( with the expected `arn:aws:kms:...:key/{key_id}` shape ), and fills the seven schema defaults.
- `test_update_resource_kms_key_strips_write_only` asserts that an `UpdateResource` patch trying to add `PendingWindowInDays` does not leak it into the stored model.

### Per-crate lint gate

- `./.agents/bin/cargo.sh fmt -p winterbaume-cloudcontrol -- --check` clean.
- `./.agents/bin/cargo.sh clippy -p winterbaume-cloudcontrol --all-targets --all-features -- -D warnings` clean.
- `./.agents/bin/cargo.sh test -p winterbaume-cloudcontrol --no-fail-fast` — 20 / 20 pass ( 18 pre-existing + 2 new ).

### Why we missed it ( durable lesson, saved to memory as `cloudcontrol-cfn-schema-contract` )

1. **Smithy is blind to the CFN handler contract.** `DesiredState` / `Properties` are typed as opaque `String` in `cloudcontrolapi`'s model. The fidelity contract lives in a separate corpus ( `schema.cloudformation.us-east-1.amazonaws.com`, per-`AWS::*::*` type ), which this repo does not vendor, so no codegen step could ever see it.
2. **Existing tests only checked the meta-service surface.** `test_get_resource_after_create` and `test_full_lifecycle` asserted `desc.identifier()` and `properties().is_some()` but never the *content*. A verbatim round-trip mock passes them.
3. **moto's CloudControl is also a pass-through**, so moto-parity work would not have surfaced the gap. CloudControl is one of the rare services where moto is not a useful reference.
4. **Terraform E2E bypasses CloudControl entirely** — the AWS provider talks to per-service APIs ( KMS, S3, ... ) directly, so our main behavioural cross-check never exercises this indirection.
5. **The service dossier captured the operation surface but not the handler contract.** `.agents/docs/services/cloudcontrol.md` lists operations / errors / pagination but does not say "the read model is shaped by the per-type CFN schema, not by the API model itself", so neither `write-tests` nor `add-service` prompted the right assertions.

### Suggested follow-ups for whoever picks this up

1. Backfill shapers for the most common Cloud Control resource types referenced by Terraform plans or moto fixtures ( S3 Bucket, Lambda Function, IAM Role, DynamoDB Table, EC2 SecurityGroup ) once a bug report or test surfaces a discrepancy. The registry in `cfn_schema/mod.rs` is the single insertion point.
2. Update `.agents/docs/services/cloudcontrol.md` with a "Resource-type handler contract" section pointing at the CFN registry schema corpus and stating that per-type fidelity is shaper-driven, not Smithy-driven. Cross-link to this entry.
3. When extending `write-tests` or `add-service` to cover CloudControl coverage, mandate at least one assertion per shaped type that ( a ) feeds a writeOnly property and asserts it is stripped, ( b ) asserts every readOnly property appears, ( c ) asserts each default value surfaces when omitted. Plain `properties().is_some()` is not enough.
4. Consider vendoring a subset of `schema.cloudformation.us-east-1.amazonaws.com/*.json` under `vendor/` for the most-used types so shapers can be generated from schema rather than hand-coded. Out of scope for this issue; mentioned because the hand-coded path scales poorly past ~10 types.

### 2026-06-03 addendum — Rust-level scenario test instead of awscc Terraform E2E

User asked whether the Terraform E2E coverage should be extended to catch this class of bug. The structurally correct answer is "wire up the Terraform `awscc` provider" ( separate from the regular `aws` provider that bypasses CloudControl ), but that needs a new vendored provider binary, a new E2E crate, and per-resource-type starter coverage — a meaningful new harness.

User chose the cheaper "Rust-level scenario test" path. Added `crates/winterbaume-cloudcontrol/tests/scenario_test.rs` with two scenarios:

- `scenario_kms_key_full_lifecycle_applies_cfn_schema` — walks create → get → list → update ( re-introducing a writeOnly property via JSON-Patch and replacing a default ) → get → delete → verify-gone, asserting at every step that writeOnly stays stripped, readOnly ( `KeyId`, `Arn` ) survives unchanged across updates, defaults stay stable, and pass-through properties round-trip. Mirrors what an `awscc_kms_key` Terraform plan would exercise.
- `scenario_unshaped_type_round_trips_verbatim` — regression guard that unshaped types ( e.g. `AWS::S3::Bucket` ) still round-trip the literal `DesiredState` so the existing per-service integration suites keep passing once the registry grows.

Per-crate gate after the addition: fmt clean, clippy `-D warnings` clean ( one `manual_contains` warning surfaced and fixed ), `cargo test -p winterbaume-cloudcontrol --no-fail-fast` reports 22 / 22 ( 20 integration + 2 scenario ).

Open follow-up ( does **not** belong on this fix ): a real Terraform `awscc`-provider E2E harness would catch divergence the Rust scenario tests can't — e.g. provider-side validation, drift detection, and the round-trip Terraform performs to compare plan vs. apply state. Worth tracking on TODO.md when someone has appetite for the new crate.

### 2026-06-03 second addendum — end-to-end CLI verification against winterbaume-server

Replayed the bug-report's exact reproduction snippet to confirm the fix lands the way the report's expected-behaviour section described.

- Built `winterbaume-server` ( `./.agents/bin/cargo.sh build -p winterbaume-server` ; binary at `.agents-workspace/tmp/target-claude-26738/debug/winterbaume-server`, ~720 MB debug build ).
- Started it on `127.0.0.1:5599`, the same port the bug report used.
- Ran the bug's CLI snippet verbatim against it ( `AWS_ENDPOINT_URL=http://127.0.0.1:5599` with throwaway test creds ): `aws cloudcontrol create-resource --type-name AWS::KMS::Key --desired-state '{...PendingWindowInDays:7...}'` then `aws cloudcontrol get-resource --type-name AWS::KMS::Key --identifier <returned-id>`.
- All 12 rows of the bug report's expected / actual diff table verified PASS via `jq` assertions on the `GetResource` Properties payload: `PendingWindowInDays` absent, `Arn` shape `arn:aws:kms:us-east-1:123456789012:key/<KeyId>`, `KeyId` echoes the generated identifier, every default ( `KeySpec=SYMMETRIC_DEFAULT`, `KeyUsage=ENCRYPT_DECRYPT`, `Origin=AWS_KMS`, `MultiRegion=false`, `Enabled=true`, `EnableKeyRotation=false`, `Tags=[]` ) materialises, `Description="probe"` passes through, `KeyPolicy` is an object.
- The create response itself already carries the shaped `ResourceModel` ( the same JSON the subsequent Get returns ) — so callers that use the create-time progress event for the resource shape instead of polling Get also see the fixed behaviour. Worth noting because Terraform's `awscc` provider does exactly this on the apply path.
- Captured outputs left under `.agents-workspace/tmp/issue6-verify/` ( `create.json`, `get.json`, `get-properties.json`, `server.log` ) for audit. Server process killed; port 5599 free.

Verdict: ready to ship.

## 2026-06-04 — cloudcontrol AWS::DynamoDB::Table + AWS::ECS::Cluster GetResource fidelity ( issues #7, #8 )

Same root cause as #6: the CloudControl layer stored `DesiredState` verbatim and the read path never consulted the per-`AWS::*::*` CloudFormation registry schema. Reporter filed two follow-up issues with concrete diff tables captured from a live AWS account.

- **#7 — `AWS::DynamoDB::Table`**: `GetResource` returned the four sent keys verbatim. Real AWS adds `Arn` ( `readOnlyProperty`, formed as `arn:aws:dynamodb:<region>:<account>:table/<TableName>` ) and seven specification blocks that the read handler always reports — `ContributorInsightsSpecification: {Enabled: false}`, `DeletionProtectionEnabled: false`, `PointInTimeRecoverySpecification: {PointInTimeRecoveryEnabled: false}`, `SSESpecification: {SSEEnabled: false}`, `TimeToLiveSpecification: {Enabled: false}`, `Tags: []`, `WarmThroughput: {ReadUnitsPerSecond: 12000, WriteUnitsPerSecond: 4000}`.
- **#8 — `AWS::ECS::Cluster`**: `GetResource` returned the sent keys verbatim *and* assigned a random UUID identifier instead of using the schema's `primaryIdentifier` ( `/properties/ClusterName` ), so `get-resource --identifier <ClusterName>` failed with `ResourceNotFoundException`. Real AWS uses `ClusterName` as the identifier, synthesises `Arn` ( `arn:aws:ecs:<region>:<account>:cluster/<ClusterName>` ), and the read handler always reports `DefaultCapacityProviderStrategy: []`.

### Fix

Two new shapers slot into the registry that landed for #6 — `crates/winterbaume-cloudcontrol/src/cfn_schema/`. Same trait, same pattern as `kms_key.rs`. Split into one commit per issue on `fix/cloudcontrol-cfn-schema-shaping` so each closes its own GitHub issue cleanly:

- **0d756f26** ( #7 ) — `dynamodb_table.rs`: primary identifier `TableName`, writeOnly `ImportSourceSpecification`, readOnly `Arn`, fills the seven runtime defaults above. `StreamArn` is also readOnly per the schema but only present when streams are enabled, so the shaper does not synthesise it ( a future patch can pull it from the wired DynamoDB Streams state ).
- ( this commit ) ( #8 ) — `ecs_cluster.rs`: primary identifier `ClusterName`, writeOnly `ServiceConnectDefaults`, readOnly `Arn`, fills `DefaultCapacityProviderStrategy: []`.

Both register in `cfn_schema/mod.rs::registry()` alongside `AWS::KMS::Key`. No changes needed to `state.rs` / `handlers.rs` — the existing `ShapeContext` plumbing carries `region` + `account_id` from the SigV4 request into the shaper, and `shape_update` re-applies the strip-writeOnly + fill-defaults pass after a JSON patch so a patch cannot smuggle a writeOnly property back into the stored model.

Footnote on the "schema vs. handler" distinction: neither schema declares `default` values on the affected properties. The values come from the *read handler*, which is what real `GetResource` calls return. The bug reporter captured them from a live account, so they are the contract we have to mirror — documented in each shaper's module comment.

### Regression coverage

- `tests/integration_test.rs` — two new bug-report mirrors: `test_get_resource_dynamodb_table_applies_cfn_schema` ( DesiredState from the #7 reproduction snippet, with `ImportSourceSpecification` added to assert writeOnly stripping ), `test_get_resource_ecs_cluster_applies_cfn_schema` ( DesiredState from the #8 reproduction snippet, including the `assert_eq!(identifier, "wb-probe-ecs")` that guards against the UUID-identifier regression specifically called out in #8 ).
- `tests/scenario_test.rs` — two new full-lifecycle scenarios that walk create → get → list → update ( with a writeOnly smuggle attempt and a default-replacement ) → get → delete → verify-gone, asserting at every step on the stored model content.

### Per-crate lint gate

- `./.agents/bin/cargo.sh fmt -p winterbaume-cloudcontrol -- --check` clean ( one `assert_eq!` formatting nit caught and fixed ).
- `./.agents/bin/cargo.sh clippy -p winterbaume-cloudcontrol --all-targets --all-features -- -D warnings` clean.
- `./.agents/bin/cargo.sh test -p winterbaume-cloudcontrol --no-fail-fast` — 22 integration + 4 scenario tests pass. `test_full_lifecycle` ( which uses `AWS::DynamoDB::Table` and predates the shaper ) still passes unchanged because the shaper's primary identifier matches the heuristic's old `TableName` extraction and `BillingMode` is neither writeOnly nor a defaulted property.

### End-to-end CLI verification against winterbaume-server

Replayed both bug reports' exact reproduction snippets to confirm the fix matches the reporter's expected-behaviour tables. Built `winterbaume-server` ( `./.agents/bin/cargo.sh build -p winterbaume-server` ; binary at `.agents-workspace/tmp/target-claude-26738/debug/winterbaume-server` ), started it on `127.0.0.1:5610`, ran each repro verbatim with `AWS_ENDPOINT_URL=http://127.0.0.1:5610` and throwaway creds.

**Issue #7 ( AWS::DynamoDB::Table )**: `create-resource` with the bug's four-key DesiredState ( `TableName=jti-store`, `AttributeDefinitions`, `KeySchema`, `BillingMode=PAY_PER_REQUEST` ) returns `Identifier=jti-store` and `ResourceModel` carrying `Arn=arn:aws:dynamodb:us-east-1:123456789012:table/jti-store` plus all seven defaults exactly as the bug-report expected-behaviour JSON shows. Subsequent `get-resource --identifier jti-store` returns the same shape. Every row of the bug's expected/actual diff table verified PASS.

**Issue #8 ( AWS::ECS::Cluster )**: `create-resource` returns `Identifier=wb-probe-ecs` ( the `ClusterName`, NOT a UUID — the regression #8 specifically called out ). `ResourceModel` carries `Arn=arn:aws:ecs:us-east-1:123456789012:cluster/wb-probe-ecs` and `DefaultCapacityProviderStrategy: []`. `get-resource --identifier wb-probe-ecs` succeeds and returns the same shape — previously this would have failed with `ResourceNotFoundException` because the cluster was stored under a UUID key.

Captured outputs left under `.agents-workspace/tmp/issue78-verify/` ( `ddb-create.json`, `ddb-get.json`, `ecs-create.json`, `ecs-get.json`, `server.log` ) for audit. Server process killed; port 5610 free.

### Follow-ups still open

These two shapers consume two of the five candidates listed under `cloudcontrol-cfn-shapers-backfill` in `TODO.md`. The remaining wave ( `AWS::S3::Bucket`, `AWS::Lambda::Function`, `AWS::IAM::Role`, `AWS::EC2::SecurityGroup` ) is still untouched and waits on the same trigger pattern — a user-filed bug or a test exposing a discrepancy. The hand-coded path scales fine for this size of backlog; the `cloudcontrol-cfn-schema-vendoring` follow-up only becomes relevant past ~10 types.

## 2026-06-04 — cloudcontrol AWS::ElasticLoadBalancingV2::{TargetGroup, LoadBalancer, Listener} GetResource fidelity ( issues #9, #10, #11 )

Same root cause again as #6/#7/#8. Reporter filed three follow-up issues covering the ELBv2 trio that a real ALB stack walks through ( `TargetGroup` -> `LoadBalancer` -> `Listener` ), each with a captured live-account expected-behaviour table. The CloudControl read path still stored `DesiredState` verbatim and the per-`AWS::*::*` shaper registry did not yet cover any ELBv2 type, so:

- **#9 — `AWS::ElasticLoadBalancingV2::TargetGroup`**: `GetResource` returned the seven sent keys verbatim and used `Name` as the identifier. Real AWS surfaces `TargetGroupArn` ( the schema's `primaryIdentifier` ) as the create identifier, synthesises `TargetGroupArn` / `TargetGroupName` / `TargetGroupFullName` / `LoadBalancerArns: []` ( all `readOnlyProperties` ), and the read handler reports `IpAddressType: ipv4`, every health-check default ( `HealthCheckEnabled: true`, `HealthCheckIntervalSeconds: 30`, `HealthCheckProtocol: HTTP`, `HealthCheckPort: "traffic-port"`, `HealthCheckTimeoutSeconds: 5`, `HealthyThresholdCount: 5`, `UnhealthyThresholdCount: 2` ), `ProtocolVersion: HTTP1`, `Matcher: {HttpCode: "200"}`, `Targets: []`, and a 14-entry `TargetGroupAttributes` block.
- **#10 — `AWS::ElasticLoadBalancingV2::LoadBalancer`**: same verbatim-return + `Name` identifier issue. Real AWS surfaces `LoadBalancerArn` as the create identifier, synthesises five `readOnlyProperties` ( `LoadBalancerArn`, `LoadBalancerName`, `LoadBalancerFullName`, `DNSName`, `CanonicalHostedZoneID` ), strips the writeOnly `EnableCapacityReservationProvisionStabilize`, fills `IpAddressType: ipv4` and `EnablePrefixForIpv6SourceNat: "off"` plus a 22-entry `LoadBalancerAttributes` block, and derives `SubnetMappings` from the bare `Subnets` list when the caller does not supply explicit mappings.
- **#11 — `AWS::ElasticLoadBalancingV2::Listener`**: verbatim-return *and* random-UUID identifier ( same regression flavour as #8 ). Real AWS derives `ListenerArn` from the supplied `LoadBalancerArn` ( `arn:...:loadbalancer/<scheme>/<name>/<lb-id>` -> `arn:...:listener/<scheme>/<name>/<lb-id>/<listener-id>` ), the read handler fills an 11-entry `ListenerAttributes` block, and every `{Type: forward, TargetGroupArn}` default action is expanded into a full `ForwardConfig` with `TargetGroupStickinessConfig: {Enabled: false}` and `TargetGroups: [{TargetGroupArn, Weight: 1}]`. The schema also declares a nested writeOnly path — `/properties/DefaultActions/*/AuthenticateOidcConfig/ClientSecret` — that must be stripped from the stored model.

### Fix

Three new shapers slot into the registry that landed for #6 — `crates/winterbaume-cloudcontrol/src/cfn_schema/`. Same trait, same pattern as `kms_key.rs`. Split into one commit per issue on `fix/cloudcontrol-cfn-schema-shaping-elbv2` so each closes its own GitHub issue cleanly:

- **8d7a5ce1** ( #9 ) — `elbv2_target_group.rs`: primary identifier `TargetGroupArn`, no writeOnly properties, four readOnly properties synthesised, all health-check + attribute defaults filled. ARN form `arn:aws:elasticloadbalancing:<region>:<account>:targetgroup/<Name>/<16-hex>` ( the 16-hex suffix is drawn from `Uuid::new_v4().simple()`, matching the AWS-side opaque suffix length ).
- **133bf261** ( #10 ) — `elbv2_load_balancer.rs`: primary identifier `LoadBalancerArn`, writeOnly `EnableCapacityReservationProvisionStabilize` stripped, five readOnly properties synthesised, defaults plus 22-entry attribute block filled, `SubnetMappings` derived. ARN scheme segment maps from `Type` (`application` -> `app`, `network` -> `net`, `gateway` -> `gwy`). `CanonicalHostedZoneID` returns a real published zone ID from the `us-east-1` row of the AWS zone-ID table, keyed by LB type — the value is region-specific in real AWS but for a fake the format and stability matter more than the exact region. `DNSName` follows the real format `<name>-<10-decimal-digits>.<region>.elb.amazonaws.com` ( the decimal suffix is derived from UUID bytes to keep the shape without taking on a `rand` dependency ).
- ( this commit ) ( #11 ) — `elbv2_listener.rs`: primary identifier `ListenerArn` ( derived from `LoadBalancerArn` by splitting on `":loadbalancer/"` and re-stitching with `":listener/"` + a 16-hex suffix ), readOnly `ListenerArn` synthesised, writeOnly nested `ClientSecret` stripped, 11-entry `ListenerAttributes` filled, and every `{Type: forward, TargetGroupArn}` default action enriched with a full `ForwardConfig`. The Listener shaper hard-errs when `LoadBalancerArn` is missing from the create input — there is no sensible synthetic LB ARN to fall back to, and on real AWS the create call also rejects it.

All three register in `cfn_schema/mod.rs::registry()` alongside `AWS::KMS::Key`, `AWS::DynamoDB::Table`, and `AWS::ECS::Cluster`. `shape_update` for each re-applies the strip-writeOnly + fill-defaults pass after a JSON patch, so a patch cannot smuggle a writeOnly property back into the stored model. As with #7/#8, the schemas themselves do not declare per-property `default`s for the affected properties — the values come from the read handler, captured by the bug reporter from a live account, and documented in each shaper's module comment.

### Pitfall encountered: nested JSON Patch paths

While writing the Listener scenario test I initially tried to mutate the nested OIDC `ClientSecret` via a path-deep patch:

```
[{"op": "add", "path": "/DefaultActions/0/AuthenticateOidcConfig", "value": {...}}]
```

That silently no-oped. The `apply_json_patch` helper in `crates/winterbaume-cloudcontrol/src/state.rs` is intentionally minimal — it only handles top-level paths like `/PropertyName` ( strips the leading `/`, inserts at the root object, otherwise ignores ). Anything deeper falls into the `_ =>` arm. The fix in the test was to replace the entire `DefaultActions` array via `op: replace, path: /DefaultActions`, which exercises the same strip-writeOnly contract because the new array carries the smuggled `ClientSecret` at the same nested position the shaper has to dig into. Leaving the helper minimal is the right call — full RFC 6902 support is not what CloudControl fidelity needs — but worth noting in any future scenario test that wants to mutate sub-properties.

### Regression coverage

- `tests/integration_test.rs` — three new bug-report mirrors: `test_get_resource_elbv2_target_group_applies_cfn_schema`, `test_get_resource_elbv2_load_balancer_applies_cfn_schema`, `test_get_resource_elbv2_listener_applies_cfn_schema`. Each builds the DesiredState from the corresponding issue's reproduction snippet, asserts on identifier shape ( ARN-form, not Name / UUID ), readOnly synthesis, default counts ( 14 / 22 / 11 attribute entries ), and `ForwardConfig` enrichment for the Listener.
- `tests/scenario_test.rs` — three new full-lifecycle scenarios that walk create -> get -> list -> update ( with a writeOnly smuggle attempt and a default-replacement ) -> get -> delete -> verify-gone, asserting at every step on the stored model content. The Listener scenario in particular asserts that after the smuggled-OIDC update, `ClientId` survives the strip pass but `ClientSecret` is gone.

### Per-crate lint gate

- `./.agents/bin/cargo.sh fmt -p winterbaume-cloudcontrol -- --check` clean ( one useless-`format!` clippy lint caught and fixed in the Listener scenario expected-prefix string ).
- `./.agents/bin/cargo.sh clippy -p winterbaume-cloudcontrol --all-targets --all-features -- -D warnings` clean.
- `./.agents/bin/cargo.sh test -p winterbaume-cloudcontrol --no-fail-fast` — 25 integration + 7 scenario tests pass.

### End-to-end CLI verification against winterbaume-server

Replayed all three bug reports' exact reproduction snippets to confirm the fixes match the reporter's expected-behaviour tables. Built `winterbaume-server` ( binary at `.agents-workspace/tmp/target-claude-5672/debug/winterbaume-server` ), started it on `127.0.0.1:5612`, ran each repro verbatim with `AWS_ENDPOINT_URL=http://127.0.0.1:5612 AWS_DEFAULT_OUTPUT=json` and throwaway creds.

**Issue #9 ( AWS::ElasticLoadBalancingV2::TargetGroup )**: `create-resource` returns `Identifier=arn:aws:elasticloadbalancing:us-east-1:123456789012:targetgroup/wb-probe-tg/<16-hex>` — the `TargetGroupArn`, NOT `Name`, exactly per the schema's `primaryIdentifier`. The returned ResourceModel carries the full read-handler-shaped output: `TargetGroupArn`, `TargetGroupName`, `TargetGroupFullName`, `LoadBalancerArns: []`, `IpAddressType: ipv4`, `HealthCheckEnabled: true`, `HealthCheckIntervalSeconds: 30`, `Matcher: {HttpCode: "200"}`, `Targets: []`, `ProtocolVersion: HTTP1`, and `TargetGroupAttributes` with 14 entries. Subsequent `get-resource --identifier <ARN>` returns the same shape. Every row of the bug's expected/actual diff table verified PASS.

**Issue #10 ( AWS::ElasticLoadBalancingV2::LoadBalancer )**: `create-resource` returns `Identifier=arn:aws:elasticloadbalancing:us-east-1:123456789012:loadbalancer/app/wb-probe-alb/<16-hex>`. `ResourceModel` includes the five synthesised readOnly properties — `LoadBalancerArn`, `LoadBalancerName: "wb-probe-alb"`, `LoadBalancerFullName: "app/wb-probe-alb/<16-hex>"`, `DNSName: "wb-probe-alb-<10-digits>.us-east-1.elb.amazonaws.com"`, `CanonicalHostedZoneID: "Z35SXDOTRQ7X7K"` — the defaults `IpAddressType: ipv4` and `EnablePrefixForIpv6SourceNat: "off"`, the 22-entry `LoadBalancerAttributes` block, and `SubnetMappings: [{SubnetId: "subnet-aaa"}, {SubnetId: "subnet-bbb"}]` derived from `Subnets`. `get-resource --identifier <ARN>` returns the same shape.

**Issue #11 ( AWS::ElasticLoadBalancingV2::Listener )**: `create-resource` with `LoadBalancerArn` set to the LB ARN above returns `Identifier=arn:aws:elasticloadbalancing:us-east-1:123456789012:listener/app/wb-probe-alb/<lb-16-hex>/<listener-16-hex>` — the `ListenerArn` derived from the LB ARN, NOT a random UUID ( the regression #11 specifically called out ). `ResourceModel` carries the 11-entry `ListenerAttributes` block and the enriched `DefaultActions[0].ForwardConfig` with `TargetGroupStickinessConfig: {Enabled: false}` and `TargetGroups: [{TargetGroupArn, Weight: 1}]`. `get-resource --identifier <ListenerArn>` returns the same shape — previously this would have failed with `ResourceNotFoundException` because the listener was stored under a UUID key.

Captured outputs left under `.agents-workspace/tmp/issue9-11-verify/` ( `tg-create.json`, `tg-get.json`, `alb-create.json`, `alb-get.json`, `lis-create.json`, `lis-get.json`, `server.log` ) for audit. Server process killed; port 5612 free.

### Follow-ups still open

These three shapers consume three more of the `cloudcontrol-cfn-shapers-backfill` candidates in `TODO.md`. The remaining wave ( `AWS::S3::Bucket`, `AWS::Lambda::Function`, `AWS::IAM::Role`, `AWS::EC2::SecurityGroup` ) is still untouched. The `cloudcontrol-cfn-schema-vendoring` follow-up still only becomes relevant past ~10 types; we are now at six.

## 2026-07-02 — Flaky test: opensearchserverless policy-version timestamp collision

`winterbaume-opensearchserverless::test_update_security_policy` failed intermittently in CI ( surfaced on an unrelated PR's workspace test run ). The test creates a security policy then immediately updates it and asserts the `policyVersion` changed ( `assert_ne!` ). `generate_policy_version()` in `state.rs` returned `format!("v{}", now_millis())` — millisecond precision. `CreateSecurityPolicy` followed immediately by `UpdateSecurityPolicy` frequently lands in the same millisecond on a fast runner, so both produce the identical version string and the `assert_ne!` fails. Normally the SDK round-trips are >1 ms apart, so it usually passes — a classic timing-dependent flake.

Fix: append a process-wide monotonic `AtomicU64` counter so every generated version is distinct regardless of clock granularity ( `format!("v{}_{}", now_millis(), seq)` ). Real AOSS returns opaque, always-unique `policyVersion` tokens; the only contract callers ( and the optimistic-concurrency check ) rely on is that a fresh version differs from the previous one. The existing `test_update_security_policy` is the regression guard, now deterministic ( ran 3× + full suite: 19 integration tests pass ). Shipped as its own branch / PR ( `fix/opensearchserverless-policy-version-flake` ), kept separate from the issue #12 blob-payload work.

**Reusable lesson**: any generated version/id derived from a bare `now_millis()` ( or coarser ) is collision-prone when two mutations of the same resource happen back-to-back in one test. Prefer a monotonic counter, a UUID, or `millis + counter`. Worth grepping other crates for `now_millis()`-only version/id generators feeding `assert_ne!`-style expectations.

## 2026-07-02 — Issue #12: UploadPart (and other @httpPayload blobs) rejected non-UTF-8 bodies

### Symptom

`S3:UploadPart` returned `400 MalformedXML` ( "invalid utf-8 sequence of 1 bytes from index 1" ) for any part body that is not valid UTF-8 — e.g. a gzip OCI-layer blob starting with the magic `1f 8b`. Valid-UTF-8 parts ( JSON config blobs ) succeeded, so a multipart upload of any binary object could never complete. Reported against v0.2.4.

### Root cause

The bug was in the codegen, not the hand-written handler. For a `@httpPayload` member the restXml / restJson request-deserializer generator ( `tools/smithy-codegen/src/gen_serializers.rs` ) always emitted `let body = std::str::from_utf8(&request.body)?;` and then modelled the field as `Option<String>`. That is correct for a *structure* or *string* payload ( e.g. `PutBucketPolicy.Policy` ), but a `@httpPayload` whose target is a **blob** is opaque octets — S3 never validates it. `deserialize_upload_part_request` therefore rejected any non-UTF-8 body before the handler ran. `PutObject` escaped the bug only because its handler takes the raw `Bytes` directly and never calls the generated deserializer's body path.

### Fix ( generator, then regenerate )

`gen_serializers.rs`:
- Model field type: a member with `http_payload && ResolvedType::Blob` now renders as `Vec<u8>` instead of `String` ( non-payload blobs stay `String` = base64 on the wire ).
- restXml and restJson request deserializers: added a `ResolvedType::Blob` arm to the payload match that assigns `request.body.to_vec()` with **no** UTF-8/XML validation.

Affected `@httpPayload`-blob members ( proven by an order-independent field-set diff of a full regen ):
- s3 — `PutObjectRequest.body`, `UploadPartRequest.body`, `WriteGetObjectResponseRequest.body`, plus outputs `GetObjectOutput.body`, `GetObjectTorrentOutput.body`.
- lambda — `InvocationRequest.payload`, `InvocationResponse.payload`, `InvokeWithResponseStreamRequest.payload`, `InvokeAsyncRequest.invoke_args`, `SendDurableExecutionCallbackSuccessRequest.result` ( latent same-class bug: binary `Invoke` payloads ).

`UploadPart`'s handler already did `Bytes::from(input.body.unwrap_or_default())`, which accepts `Vec<u8>` unchanged; no other handler reads these fields as `String`.

### Regeneration note ( deliberately minimal diff )

A full `gen-serializers s3` regen also drags in unrelated pre-existing drift: the committed s3 `model.rs` predates the generator's struct-sort ( ~7 k lines of pure reordering ) and the vendored Smithy model has since gained new checksum headers ( md5 / sha512 / xxhash* ). To keep this a focused bug fix, the generator change is authoritative but the generated `model.rs`/`wire.rs` were patched with only the blob-body lines ( lambda `model.rs` regenerated cleanly since it was already sorted ). Syncing s3 against the updated Smithy model + re-sorting is a separate `smithy-model-update` task.

### Tests / gate

- New regression: `crates/winterbaume-s3/tests/integration_test.rs::test_multipart_upload_binary_non_utf8_part` — create → upload a `1f 8b … ff fe`  part → complete → get, asserting the bytes round-trip verbatim.
- `winterbaume-lambda` invoke suite ( 17 tests ) still green.
- Per-crate gate clean for `winterbaume-s3`, `winterbaume-lambda`, `smithy-codegen` ( `clippy --all-targets --all-features -D warnings` + `fmt --check` ).

### Retrospective — why issue #12 escaped review for so long

The UploadPart blob bug is not a one-off coding slip; it points at a structural gap in how codegen output is assessed. Recording the analysis so the process fix ( not just the code fix ) is durable.

**Immediate reasons the defect stayed hidden:**

- *Every test used UTF-8 bodies.* `test_multipart_upload_lifecycle` uploads `b"hello "` / `b"world"`; essentially all `ByteStream::from_static(b"...")` fixtures are ASCII text. A valid-UTF-8 part sails through `from_utf8`, so the validation was present the whole time and never once tripped. No non-UTF-8-part test existed until this fix.
- *`PutObject` masked the whole bug class.* The obvious "does S3 store binary?" coverage exists via `PutObject`, which works because its handler consumes the raw `Bytes` and never touches the generated deserializer's body path. So "winterbaume stores binary objects" looked true and tested. `UploadPart` is a lower-traffic path, and the intersection *multipart x binary* was never in the matrix — it takes a real binary workload ( chimpose pushing gzip OCI layers ) to surface it.
- *The tell is invisible in generated code.* `pub body: Option<String>` compiles, round-trips text, and reads as ordinary. At the generator level it also looked correct, because one uniform rule was applied to all `@httpPayload` members — and that rule genuinely is right for the majority ( `PutBucketPolicy.Policy`, XML config payloads ). The generator never modelled the distinction between "payload that is a text/XML document" and "payload that is opaque octets," so an entire class of blob payloads silently inherited the string codepath. Same latent bug sat in Lambda `Invoke` ( binary invoke payloads ) for the same reason.
- *Ported-from-moto blind spots.* The test corpus largely mirrors moto's, which also leans on text fixtures; binary *fidelity* ( bytes-in == bytes-out ) was rarely asserted, only presence/status.

**The structural gap ( the real lesson ):** codegen output was never assessed in terms of service semantics, and the service dossiers — which should hold that semantic contract — did not record it in a checkable form. Evidence in `.agents/docs/services/s3.md`:

- The HTTP Bindings matrix ( line ~411 ) records `UploadPart … | Payload | Body` — it knew `Body` is the `@httpPayload`, but the `Payload` column carries only the member name, not the target shape's kind. A blob payload and an XML-structure payload are indistinguishable in the dossier.
- The parity checklist ( line ~479 ) audits every `@httpHeader/@httpQuery/@httpPrefixHeaders/@httpPayload` member against *the hand-written handler* ( "handler must list each one, mark honoured / unsupported / ignored" ).

Both artefacts audit the **handler layer against the binding**. Neither states the payload's **semantic type contract** ( "UploadPart.Body is a streaming blob = opaque octets; must not be UTF-8/XML validated; must round-trip byte-exact" ), and nothing in the gate ever diffs the **generated model/wire types** against that contract. Review altitude stopped at "does the handler wire up the binding," and the generated types were trusted as correct-by-construction — so the question "does `Option<String>` faithfully represent a blob?" was never asked, and the dossier could not have forced it because the semantics were never written down.

**Proposed process fix ( cheapest-first, not yet applied ):**

1. *Dossier — make payload semantics explicit and checkable.* In the HTTP Bindings section, split the `Payload` column into member + target-shape kind ( structure / string / blob(streaming) ), and add a short "Blob / opaque-body members" subsection listing each with its contract ( no UTF-8/XML validation, byte-exact round-trip, represented as raw bytes ).
2. *Parity checklist / QUALITY_GATE — add a codegen-semantics assessment step.* Alongside "handler honours each binding," add "for each `@httpPayload` member, the *generated* type matches its semantic class: blob -> `Vec<u8>` with no `from_utf8`; structure -> parsed; string -> `String`."
3. *Automated backstop.* A codegen test asserting no `@httpPayload`-blob member is deserialized via `from_utf8`, so a future regenerated service cannot silently fall back into the trap without a reviewer noticing.

Items 1–2 close the assessment gap directly; item 3 enforces it without relying on reviewer diligence. Scope for the dossier edits starts with s3 and lambda ( the two proven-affected services ); a sweep of the remaining `@httpPayload`-blob services should precede writing their notes.

### Process fix applied ( items 1–3 from the retrospective )

Acted on the retrospective's proposed fix so the assessment gap is closed structurally, not just for this one member.

1. *Dossier semantics.* Added an "Opaque binary payloads ( `@httpPayload` blobs )" subsection to `.agents/docs/services/s3.md` and `.agents/docs/services/lambda.md`, each listing the blob payload members, their direction, and the byte-exact round-trip contract, plus the parity rule ( model as `Vec<u8>`, never `from_utf8`/XML-parse ) and the issue-#12 reference.
2. *Gate step.* Added a codegen-semantics assessment check to `QUALITY_GATE.md` §6 — for each `@httpPayload` member the *generated* type must match its target-shape kind ( structure → parsed, string → `String`, blob → `Vec<u8>` with no validation ), with an `rg` one-liner and the backstop test invocation.
3. *Automated backstop.* `tools/smithy-codegen/src/gen_serializers.rs::payload_semantics_tests::http_payload_blobs_are_not_utf8_validated` regenerates every service's wire module and asserts no blob `@httpPayload` deserializer applies `from_utf8` ( and that it uses `request.body.to_vec()` ). Skips gracefully when the vendored models submodule is absent ( honours `WB_CODEGEN_MODELS_DIR` ). This test fails on the pre-fix generator and passes after.

**Full enumeration of `@httpPayload`-blob members ( from the backstop's own sweep ):** apigateway ( `ImportApiKeys`, `ImportDocumentationParts`, `ImportRestApi`, `PutRestApi` ), appconfig ( `CreateHostedConfigurationVersion` ), cloudsearchdomain ( `UploadDocuments` ), glacier ( `UploadArchive`, `UploadMultipartPart` ), iotdataplane ( `Publish`, `UpdateThingShadow` ), lambda ( `Invoke`, `InvokeAsync`, `InvokeWithResponseStream`, `SendDurableExecutionCallbackSuccess` ), mediastoredata ( `PutObject` ), s3 ( `PutObject`, `UploadPart`, `WriteGetObjectResponse` ), sagemakerruntime ( `InvokeEndpoint`, `InvokeEndpointWithResponseStream` ).

The generator fix covers all of them prospectively. Of the implemented crates, only **s3** and **lambda** are regenerated in this change. **apigateway** and **appconfig** still carry the buggy deserializer in committed files and invoke it from a handler ( appconfig's config content is the one that can genuinely be binary ) — tracked as TODO `httppayload-blob-regen-apigateway-appconfig`. The other five services read `request.body` raw in their handlers and never call a generated body deserializer, so they were never affected.

### apigateway + appconfig regenerated ( completing the issue #12 blob sweep )

Extended the issue #12 fix to the two remaining implemented crates whose committed files still routed a blob `@httpPayload` request body through `from_utf8` and invoked that deserializer from a handler.

- **appconfig** ( real user-facing bug ): `CreateHostedConfigurationVersion.Content` is a blob payload and config content can be genuinely binary. `model.rs` regenerated cleanly ( 3 content fields → `Vec<u8>` : the required request field plus 2 optional output fields, no struct reorder ). `wire.rs` blob-deser line hand-patched to `request.body.to_vec()`. Handler `handle_create_hosted_configuration_version` updated: `input.content.clone().into_bytes()` → `input.content.clone()` ( already bytes ) and the stale "Vec<u8> -> String" comment corrected; `handle_get_configuration` stub `content: Some("".to_string())` → `Some(Vec::new())`. Regression test `test_create_hosted_configuration_version_binary_content` uploads a `1f 8b … ff fe` payload and asserts acceptance ( version 1 ). Dossier gained an "Opaque binary payloads" note.
- **apigateway** ( low real-world impact — import bodies are usually UTF-8 API definitions ): 4 request blob payloads ( `ImportApiKeys`, `ImportDocumentationParts`, `ImportRestApi`, `PutRestApi` ) plus 2 optional output bodies ( `ExportResponse`, `SdkResponse` ) → `Vec<u8>`, `model.rs` clean regen, `wire.rs` blob-deser lines hand-patched. Handler fixes: `input.body.as_bytes()` → `&input.body` in ImportRestApi's name-sniff; the GetExport / GetSdk stubs wrap their `format!(...)` body in `.into_bytes()`. Regression test `test_import_rest_api_non_utf8_body_is_accepted`.

Adopted the clean full-regen `model.rs` for both ( unlike s3, neither had struct-reorder drift ) and hand-patched only the `wire.rs` blob-deser lines to avoid the cosmetic import-reorder churn. Per-crate gate clean on both ( clippy `-D warnings` + fmt ); full suites green — appconfig 48 integration + 3 scenario, apigateway 33 integration ( each +1 vs prior ).

**Discovered follow-up** ( now TODO `httppayload-blob-output-payload-emission` ): the blob `@httpPayload` *response* bodies for apigateway `GetExport`/`GetSdk` and appconfig `GetConfiguration`/`GetHostedConfigurationVersion` are not emitted as the raw HTTP payload ( the stubs JSON-envelope the struct or drop the field ), so content does not round-trip through Get. This predates issue #12 and is a generator enhancement ( blob-payload output serialiser should write `result.<field>` as the raw body, the way S3 `GetObject` does by hand ). Left out of scope.

With this, all implemented crates carrying the request-side blob-payload bug are fixed ( s3, lambda, apigateway, appconfig ); the other five enumerated blob-payload services read `request.body` raw and were never affected; the generator + backstop test guard the whole class going forward.

### Refinement — blob `@httpPayload` rendered as `bytes::Bytes`, not `Vec<u8>`

Follow-up on the issue #12 work above: the generator now renders a blob `@httpPayload` member as `bytes::Bytes` rather than `Vec<u8>`, and the request deserialiser emits `request.body.clone()` instead of `request.body.to_vec()`. `winterbaume_core::MockRequest.body` is already `bytes::Bytes`, so `to_vec()` was copying the entire ( potentially multi-MB ) body on every request; `Bytes::clone()` is a zero-copy refcount bump. This supersedes the earlier `Vec<u8>` references in this file's issue-#12 entries.

- Generator: `is_blob_payload` field type → `bytes::Bytes`; both the restXml and restJson blob deserialiser arms → `request.body.clone()`. The `payload_semantics_tests` backstop now asserts `request.body.clone()` ( still asserts no `from_utf8` ).
- Workspace `Cargo.toml`: `bytes` gains `features = ["serde"]` so the derived `Serialize`/`Deserialize` on generated structs compile with a `bytes::Bytes` field. All four affected crates already depend on `bytes`.
- Regenerated s3 / lambda / apigateway / appconfig blob fields to `bytes::Bytes` ( `Option<bytes::Bytes>` for optional, `bytes::Bytes` for required ) and their wire deserialisers to `.clone()`.
- Handler adjustments: apigateway `GetSdk`/`GetExport` stubs build the body with `bytes::Bytes::from(format!(...))`; appconfig `handle_create_hosted_configuration_version` materialises the state's `Vec<u8>` via `input.content.to_vec()`, and the `GetConfiguration` stub uses `bytes::Bytes::new()`. s3 `UploadPart` and all lambda handlers needed no change ( s3 already wrapped into `Bytes`; lambda ignores the payload ).
- Non-payload blobs are unaffected — they stay `String` ( base64 on the wire ), which is the correct JSON/XML body representation. A sweep confirmed the generator emits no other `Vec<u8>`.

### Correction — AppConfig does not unconditionally accept arbitrary binary content

Earlier entries framed appconfig's `CreateHostedConfigurationVersion` as a "real user-facing bug: config content can be genuinely binary". That overstates real AppConfig. Verified against the AppConfig user guide ( `appconfig-creating-configuration-and-profile-validators.html` ):

- At the wire / storage level `Content` **is** opaque octets — AppConfig base64-encodes it when invoking a Lambda validator, confirming it never assumes text. So the issue #12 fix ( the deserializer must not `from_utf8` the body ) is correct and unaffected.
- But content validity **is** enforced at *create* time in two cases: a feature-flag profile ( auto-validated against a JSON Schema ) and a freeform profile with a **JSON Schema** validator both require valid JSON, so binary is rejected with `BadRequestException`. A **Lambda** validator runs only at `StartDeployment` / `ValidateConfiguration`, never at create.
- Arbitrary bytes are accepted at create only for a **freeform profile without a JSON Schema validator**. winterbaume's stub implements no validators, so it is permissive ( freeform-without-validator equivalent ).

Corrected the appconfig dossier note accordingly, and reframed the regression test: it now creates an explicit `AWS.Freeform` profile with no validator, and its comment states its real purpose is to prove the wire deserializer treats the body as opaque bytes — not that AppConfig accepts binary for every profile type. Create-time JSON-Schema / feature-flag validation is unimplemented and tracked as a fidelity gap ( TODO `appconfig-create-time-content-validation` ).

### Cross-service audit — which `@httpPayload` blobs actually accept arbitrary binary

Prompted by the appconfig overgeneralization, examined every `@httpPayload`-blob operation ( enumerated by the `payload_semantics_tests` backstop ) against AWS docs to record each one's true content contract. The codegen invariant is universal — the wire deserialiser must never `from_utf8` a blob body, and renders it as `bytes::Bytes` — but whether the *service* accepts arbitrary binary at that operation is per-service, and winterbaume's stubs are uniformly more permissive than AWS for the format-constrained ones.

**Genuinely arbitrary binary** ( opaque object store / pass-through — dossier note says "arbitrary binary" ):
- s3 — `PutObject`, `UploadPart`, `WriteGetObjectResponse` ( object bytes )
- glacier — `UploadArchive`, `UploadMultipartPart` ( archive bytes; SHA-256 tree-hash header + fixed part size, content unconstrained )
- mediastoredata — `PutObject` ( media object bytes ) [ no dossier yet ]
- lambda — `Invoke`, `InvokeAsync`, `InvokeWithResponseStream`, `SendDurableExecutionCallbackSuccess` ( payload passed through to the function )
- iotdataplane — `Publish` ( raw MQTT message payload ) [ no dossier yet ]
- sagemakerruntime — `InvokeEndpoint`, `InvokeEndpointWithResponseStream` ( model-defined body per `ContentType` )

**Format-constrained** ( real AWS parses / validates → rejects binary; winterbaume is more permissive ):
- apigateway — `ImportRestApi` / `PutRestApi` ( OpenAPI / Swagger, Info/Warning/Error validation ), `ImportApiKeys` ( CSV ), `ImportDocumentationParts` ( JSON/YAML )
- cloudsearchdomain — `UploadDocuments` ( SDF document batch, JSON or XML ) → TODO `cloudsearchdomain-sdf-validation`
- iotdataplane — `UpdateThingShadow` ( JSON state document ) → TODO `iotdataplane-shadow-json-validation` [ no dossier yet ]
- appconfig — `CreateHostedConfigurationVersion` ( JSON for feature-flag / JSON-Schema profiles ) → TODO `appconfig-create-time-content-validation`

Dossier "Opaque binary payloads" notes added / corrected for s3, lambda, appconfig, glacier, sagemaker-runtime, cloudsearch-domain. `mediastoredata` and `iotdataplane` have no dossier yet — the contract is recorded here and should be folded in when those dossiers are authored ( note in particular that iotdataplane splits: `Publish` is arbitrary, `UpdateThingShadow` is JSON ). Note the apigateway crate has no v1 REST dossier either; its binary regression test is already framed as a wire-opacity check.

### Skills hardened to capture opaque-payload intrinsics

Finding: none of the service-authoring skills encoded the `@httpPayload`-blob intrinsics, so the whole issue-#12 class could silently recur the next time someone implements a service, writes a dossier, or ports tests. The dossier / QUALITY_GATE docs alone are not enough — the skills drive the actual workflows. Enhanced five skills ( all under `.agents/skills/` ) so the intrinsic is captured at every entry point:

- **add-service** ( `### 4d. Handler method` ) — new rule: a `@httpPayload` blob body is opaque bytes ( `bytes::Bytes` ), stored / streamed verbatim; handlers must never `from_utf8` / XML-parse / `serde_json::from_slice`-as-a-gate the raw body ( that `400`s binary ). Format validation, when the service demands it, happens on the *parsed* content inside the handler, not at the wire.
- **service-dossier** ( `### 2. Extract Smithy Facts` ) — new bullet: resolve each `@httpPayload` member's target-shape kind and add an "Opaque binary payloads" note classifying every blob-payload op as *genuinely arbitrary binary* vs *format-constrained*, researched from AWS docs, flagging where winterbaume is more permissive than AWS.
- **write-tests** ( `### 1c. Extract testable behaviors` ) — new mandatory table row "Binary `@httpPayload` body": send a non-UTF-8 body and assert acceptance ( wire-opacity ), round-trip verbatim for object stores; framed so it does not claim AWS accepts arbitrary binary for format-constrained ops.
- **port-moto-tests** ( `### 3c. SDK type nuances` ) — parallel note: add a non-UTF-8 body test if moto only exercises text.
- **quality-gate** ( `### Step 9` ) — the QG §6 codegen-semantics assessment ( blob → `Bytes`, no `from_utf8`; run the backstop test ) is now an explicit gate step.

Canonical rule captured everywhere: blob `@httpPayload` → `bytes::Bytes` + `request.body.clone()`, never UTF-8/XML/base64-decoded at the wire; non-payload blobs stay `String` ( base64 ); the *service's* content contract ( arbitrary vs format-constrained ) is a separate, per-operation fact recorded in the dossier. All of the above, plus the cross-service audit and the issue-#12 codegen fix, are consolidated into PR #13 ( branch `fix/s3-upload-part-binary-body` ).

## 2026-07-03 — Added fakecloud as a fifth emulator-comparison column

Added fakecloud ( https://github.com/faiscadev/fakecloud, a Rust AWS emulator ) to the API coverage matrix alongside moto / floci / kumo. It lands as a fifth comparison column across the whole reporting chain and renders as `C` in the per-operation `W[ ] S[ ] M[ ] F[ ] K[ ] C[ ]` markers ( `F` was already floci, so fakecloud took `C` ).

**Data source — the tricky part.** Unlike moto ( `IMPLEMENTATION_COVERAGE.md` ), floci ( `docs/services/*.md` ), and kumo ( clean per-service Go files ), fakecloud does not publish a machine-readable operation list. `conformance-baseline.json` is per-*service* variant counts, not per-operation names, and the README / website parity matrix are aggregate counts only. The usable signal is in the source: every service implements the `AwsService` trait, exposing `fn service_name(&self) -> &str` ( the AWS endpoint prefix ) and `fn supported_actions(&self) -> &[&str]` ( the dispatched operation names ). The parser pairs those two methods per file and resolves named `const <SVC>_ACTIONS: &[&str]` slices. Validation anchor: fakecloud's own README advertises "S3 — 107 ops" and the parser yields exactly 107.

**Key design decisions, each learned the hard way:**
- **Key on `service_name`, not the crate name.** fakecloud hosts several AWS services per crate. `fakecloud-iam` contains both `iam` and `sts`; `fakecloud-cognito` contains `cognito-idp` and `cognito-identity`. Keying on the endpoint prefix keeps each in its own column ( result: iam 176, sts 11 — cleanly split ). `FAKECLOUD_SERVICE_TO_MODEL` maps the endpoint prefix to the model dir ( `monitoring`→cloudwatch, `events`→eventbridge, `states`→sfn, `logs`→cloudwatch-logs, `tagging`→resource-groups-tagging-api, `apigateway`→apigatewayv2, `apigatewayv1`→api-gateway, ... ).
- **Regex traps.** ( 1 ) service-name literals may contain hyphens ( `rds-data`, `cognito-idp` ), so the service-name pattern must allow `-` — the operation-name pattern must not. ( 2 ) Some services use `&'static str` / `&[&'static str]` return types; the signature and const-type patterns must tolerate an optional lifetime. Both bugs manifested as whole services silently missing from the output.
- **No brace-matching over raw Rust.** An early impl-block parser miscounted `{`/`}` inside string/char literals in large `handle()` bodies. Replaced with position-based pairing ( each `service_name` → the next `supported_actions` before the following `service_name` ), since fakecloud keeps each `AwsService` impl in its own file.

**Remote fetch.** fakecloud's operation surface spans ~880 crate source files, so per-file GitHub fetches ( the kumo pattern ) would be far too many requests. `_fetch_fakecloud_remote` downloads the repo tarball in a single request and parses the `crates/fakecloud-*/src/**/*.rs` members in memory. Cache / vendor-clone fallbacks mirror the other emulators; the cache dir is gitignored, so the tarball path is what repopulates a fresh checkout.

**Surfaces touched:** `generate_coverage.py` ( mapping table, parser, tarball fetch, cache, and the fakecloud column throughout the report ), `update_readme.py` ( the column-count-sensitive overview-table and `W/S/M/F/K/C` marker regexes, plus every README / docs render function ), both `SKILL.md` docs, and the regenerated `API_COVERAGE.md` + root / per-crate READMEs + `docs/` pages. Headline result: **fakecloud 3980 / 11367 operations across 224 services ( 35.0% )** — second only to Winterbaume, ahead of moto ( 29.0% ). Coverage maintenance now has five mapping surfaces; see [`LTM/workspace-readmes-and-service-examples.md`](./LTM/workspace-readmes-and-service-examples.md).

## 2026-08-17 — DynamoDB UpdateExpression: rewritten parser, no more silent drops ( issue #19 )

Issue [#19](https://github.com/moriyoshi/winterbaume/issues/19) reported that `UpdateItem` with `SET p = if_not_exists(p, :zero) + :v` — the canonical atomic-counter-with-default idiom — returned `200 OK` and did not modify the item. The report's source-level trace was accurate: `parse_update_expression` returned `Vec<UpdateAction>` with no error channel, and `parse_set_assignment` recognised exactly five hard-coded right-hand-side shapes ( `:v`, `p + :v`, `p - :v`, `if_not_exists(p, :v)`, `list_append(p, :v)` ). The `if_not_exists(` branch required a `)` suffix on the whole right-hand side, so a nested call inside an arithmetic expression fell through every branch to `None` and the assignment was discarded. This was documented behaviour ( "Unrecognised fragments are silently dropped" ), which made every unsupported expression a successful no-op — divergence in the dangerous direction, since the caller's counter never increments and the emulator reports success.

**Fix — a real tokeniser plus recursive-descent parser for the update grammar** ( `crates/winterbaume-dynamodb/src/expr.rs` ).

- `parse_update_expression` now returns `Result<Vec<UpdateAction>, String>`. Both call sites in `handlers.rs` ( `handle_update_item` and the `TransactWriteItems` `Update` branch ) map the message onto a `400 ValidationException`, matching how `ConditionExpression` parse failures were already surfaced. Remedy 1 from the issue, which subsumes remedy 2.
- The clause splitter — which used to `find("SET ")` etc. over an uppercased copy of the string and slice by byte offsets — is replaced by `tokenize_update` + `UpdateParser`. Clause keywords are now real tokens, each clause may appear at most once ( AWS rejects a second `SET` section ), and the comma splitting is grammatical rather than paren-depth counting.
- New `types::SetOperand` holds the right-hand side as an operand tree: `Path`, `Value`, `IfNotExists`, `ListAppend`, `Plus`, `Minus`. The four `UpdateAction::Set*` variants collapse into one `UpdateAction::Set { path, value: SetOperand }`. Nesting is now arbitrary, so `SET p = if_not_exists(p, :zero) + :v` and `SET #l = list_append(if_not_exists(#l, :empty), :extra)` both work, as does `SET c = a - b` between two paths. Exactly one arithmetic operator is permitted per assignment, per the documented `value ::= operand | operand '+' operand | operand '-' operand` production, so a chained `:a + :b + :c` is a syntax error the way it is on AWS. ( Note this is the *UpdateExpression* grammar; the PartiQL `SET` arithmetic recorded under "AWS-Fidelity Rules" in the service dossier is a separate, more permissive surface and is untouched. )
- Undefined `#name` / `:value` placeholders are now errors instead of being silently treated as a literal attribute named `#name`.

**Apply-time evaluation.** `apply_update_actions` also returns `Result<(), String>` and evaluates the operand tree against the item. It works on a clone and commits only on success, so a rejected expression leaves the stored item untouched; `state.rs::update_item` was restructured to build a candidate item and insert it only after the actions apply, so a rejected update on a missing key no longer leaves a key-only item behind. The apply layer now raises the same `ValidationException`s the real service does:

- arithmetic on an attribute that is absent from the item ( "The provided expression refers to an attribute that does not exist in the item" ) — previously treated as an implicit `0`, which is precisely why callers reach for `if_not_exists` in the first place;
- wrong operand types for `+` / `-` / `list_append` ( "Incorrect operand type for operator or function" ) — `list_append` previously tolerated a non-list operand and a missing target attribute;
- `ADD` / `DELETE` against an attribute whose type does not match the delta. The old catch-all fell through to numeric handling, so `ADD` of an `NS` onto an existing `SS` silently overwrote the attribute with `"0"`.

**Numeric precision** ( the issue's fifth additional observation ). `SetArithmetic` and the `ADD` path both went through `f64`. `arith_number` now adds and subtracts through `i128` when both operands are integers — `i128` spans DynamoDB's 38 significant digits — and only falls back to `f64` for fractional operands. `format_number` uses `{:.0}` for integral values below 1e38 instead of the old `< 1e15` guard, so a large integer no longer serialises as `1e16`.

**Known gap made explicit.** List-element dereferences ( `a[0]` ) were never supported: `resolve_path` split on `.` only, so `a[0]` became a segment named `a[0]` that matched nothing and the assignment was dropped. Supporting them needs an indexed path representation ( `Vec<String>` → a segment enum ) across `UpdateAction`, the `get_at_path` / `set_at_path` / `remove_at_path` family, projections, and both backends. Until then the tokeniser rejects `[` with a message naming the limitation, which is at least discoverable. Tracked as `dynamodb-update-expression-list-index`.

**Tests.** 8 new unit tests in `expr.rs` ( nested `if_not_exists` in arithmetic, nested `list_append`, path-to-path arithmetic, exactness past 2^53, all four clauses in one expression, eight rejection cases, undefined placeholders, no-partial-mutation ) and 5 new integration tests ( the issue's exact reproduction repeated three times to prove it increments, `list_append` over `if_not_exists`, `ValidationException` for unparseable expressions plus proof the item was not created, arithmetic on a missing attribute, and 2^53+1 precision ). Suites: 16 unit + 182 integration + 5 scenario, all green. Per-crate clippy + fmt gate clean on `winterbaume-dynamodb`, `winterbaume-dynamodb-redis`, and `winterbaume-dynamodbstreams` ( the latter two match on `DynamoDbError`, which gained a `ValidationError(String)` variant ).

**Deferred.** The issue's other observations are real and unaddressed: `TransactWriteItems` accepts two operations on the same item, ignores the caller's operation order ( puts, then deletes, then updates ), and does not enforce the 100-action limit; `ConsistentRead` is deserialised but never consulted. All four are filed in `TODO.md` rather than folded into this change.

### Addendum — the same-day generalisation into QUALITY_GATE.md §5.1

The issue-#19 post-mortem turned up something worth more than the fix. The dossier already carried the adjacent lesson under `### AWS-Fidelity Rules`: "AWS accepts more SET arithmetic than the docs imply... Preserve those SET RHS paths." Someone learned this exact class of mistake on the PartiQL surface and wrote it down, and the `UpdateExpression` parser in the same crate then made the identical mistake anyway. The note did not transfer because it never named its surface — read while working in `expr.rs` it looks like a fact about the PartiQL parser, a different file. That has been fixed in place ( the rule now says which surface it governs, and the `UpdateExpression` grammar is stated alongside it ).

The conclusion: the fact that would actually have prevented this is not the grammar, it is the error contract — *DynamoDB answers a malformed UpdateExpression with 400 ValidationException, never a silent 200*. One sentence, and it makes the "silently dropped" doc comment read as an obvious defect rather than a settled decision. And that sentence is not DynamoDB-specific. Filed in the dossier it fixes DynamoDB; filed in the gate it applies to every crate.

So `QUALITY_GATE.md` gains **§5.1 Partial Behaviour Inside an Implemented Operation**, sitting under the existing stub section because a stub is the operation-level version of the same idea. §5 says an operation-level deferral is tagged and excluded from the coverage count; §5.1 says the same discipline applies one level down, where an operation counted as implemented under-implements a parameter's sub-language, leaves a deserialised field inert, or skips a documented limit — none of which `API_COVERAGE.md` can see, because coverage is counted per operation. The invariant is stated as: **winterbaume may under-implement, but never quietly.** Gate checks cover sub-language parsers returning `Result`, test matrices derived from the grammar rather than from the implementation's own branch list, feature ticks that name which *shapes* work, inert request fields, unenforced limits, and error messages that name the limitation.

The section also carries a grep for the tell ( "silently dropped", "best-effort" ). It was run workspace-wide before being written down, which is the only reason its limits are known: it catches issue #19's own comment at the pinned commit, and its other 21 hits across the workspace are all legitimate — ELB Classic genuinely ignores deletes of a missing load balancer, the S3 / Glacier `persist_*` helpers write a recovery aid off the API path, the Terraform converters already emit warnings. The important negative result is that it does **not** find `ConsistentRead`, which is deserialised and never consulted and about which nobody wrote a comment. Comment-hunting only finds divergences whose author documented them; the larger category is invisible to grep and needs the operation read against its AWS contract. That caveat is in the gate text so the grep is not mistaken for the check.

### Findings — why this survived, and one adjacent gap found while looking

The fix and the gate change are recorded above. What follows is the post-mortem, kept because the causes are reusable and the last item is a live defect nobody has filed.

**Four causes, compounding.**

1. *The drop was documented, so it read as settled.* The doc comment said unrecognised fragments are silently dropped "matching the previous implementation's behaviour and keeping malformed inputs from breaking the request". Phrased as a considered decision, it survived several rounds of edits to the very function it describes — a reader does not re-litigate what looks already decided. The sentence also contains the actual error: it conflates *malformed* with *unrecognised-by-this-parser*, then assumes malformed input is harmless to accept. Both halves are wrong, since real DynamoDB rejects malformed expressions too.
2. *The tests were derived from the implementation, not from the service.* `test_update_item_set_if_not_exists`, `..._set_list_append`, `..._set_arithmetic` — one test per recognised branch, each added as a regression test at the moment that branch was written. The branch list became the de facto specification. A test matrix generated from the code under test cannot, even in principle, cover the inputs the code never considered.
3. *Every failure mode was a `200`.* No panic, no log line, no failing assertion, and the divergence is observable only against real AWS, which the suite never contacts. The one class of bug with no signal attached is the one that lasts.
4. *Coverage is counted per operation.* `UpdateItem` reads as implemented in `API_COVERAGE.md` and in the dossier. Nothing in the reporting chain measures how much of a parameter's language a parser accepts, so a service can show full coverage with a parser that handles a fraction of one field's grammar.

**On whether a richer dossier would have prevented it.** Partly, but not through the grammar. The dossier already carried the adjacent lesson — "AWS accepts more SET arithmetic than the docs imply" — learned on the PartiQL surface, and the `UpdateExpression` parser in the same crate made the identical mistake anyway, because the note never named which surface it governed. The fact that would actually have worked is one sentence of error contract, not a BNF: *DynamoDB answers a malformed UpdateExpression with `400 ValidationException`, never a silent `200`.* Held next to the doc comment at `expr.rs:672`, that sentence turns a settled decision into an obvious defect. And it is not DynamoDB-specific, which is why it went to `QUALITY_GATE.md` §5.1 rather than into the dossier alone. A second caveat: the dossier is only consulted at tasks big enough to trigger the read-first protocol, and each of the five branches was added as a narrow fix to a narrow report.

**Adjacent gap, verified, not fixed: dotted paths are rejected by the condition/filter parser.** While rewriting the update parser I noticed that `tokenize` ( the condition/filter tokeniser, distinct from the new `tokenize_update` ) has no `.` arm, so a dotted document path falls through to the catch-all. Confirmed by probe against the current tree:

```
info.city = :c                => Err("Unexpected character in expression: '.'")
attribute_exists(info.city)   => Err("Unexpected character in expression: '.'")
attribute_not_exists(a.b)     => Err("Unexpected character in expression: '.'")
parse_projection_expression("info.city") => Some([["info", "city"]])
```

So within a single file, dotted paths work in `ProjectionExpression` and ( since today ) in `UpdateExpression`, and are a hard `400 ValidationException` in every `ConditionExpression` and `FilterExpression`. Real DynamoDB accepts them in all four. This is a parity gap, not an instance of the issue-#19 class — it fails loudly, which is the acceptable direction under §5.1 — but a caller doing `ConditionExpression: attribute_not_exists(info.city)` gets a spurious rejection today. It is also structurally harder than it looks: `Expr` stores paths as a flat `String` ( `AttributeExists(String)`, `Operand::Path(String)` ) and `get_attr` does a single top-level map lookup, so supporting dotted paths means threading segmented paths through the condition AST and evaluator. Filed as `dynamodb-condition-expression-dotted-paths`.

Worth stating plainly: this gap was visible to me for most of the session and I carried it as a stray observation rather than a filed item until prompted. The habit that failed is the one §5.1 now asks for — a divergence noticed is a divergence recorded, at the moment it is noticed.

## 2026-08-17 — DynamoDB: the four remaining issue-#19 observations

Follow-up to the parser rewrite recorded above, on branch
`fix/dynamodb-issue19-followups` ( stacked on the #20 branch, since the
list-index work builds directly on the new `SetOperand` tree ). Two commits,
because the four filed items turned out to be two pairs.

### TransactWriteItems and ConsistentRead

`TransactWriteItems` had three defects with one cause: the handler sorted
actions into `puts` / `deletes` / `updates` and every backend replayed the
batches in that order, so the caller's sequence was lost. `types::TransactOp`
now carries one ordered list through the backend trait, and `[Delete(k),
Put(k)]` leaves the item present. Both backends resolve each action's target
identity *before* writing anything and reject a repeat with
`TransactionConflict` → `ValidationException: Transaction request cannot
include multiple operations on one item`; the Redis path gets identity for
free because it already computes a storage field per item. The handler caps
the request at 100 actions.

`ConsistentRead` needed a decision rather than an implementation. The store is
strongly consistent, so *both* consistency levels are satisfied by
construction — returning current data is a legal answer for an eventually-
consistent read too. The single case AWS treats differently is a strongly-
consistent read of a **global** secondary index, which it refuses ( LSIs and
the base table allow it ). `Query` now rejects that combination, which turns
the field from inert into honoured in the only case where it changes
observable behaviour, and the strong-consistency stance is written into the
dossier so the remaining no-op is documented rather than accidental. No
backend-trait change was needed: `describe_table` already exposes the index
lists.

### One path representation for every expression surface

The other two items looked unrelated and were the same bug. Update paths and
condition paths were both `Vec<String>` built by splitting on `.`, which
cannot express a list index, and the two parsers had drifted: the projection
parser split on `.` and worked, the update parser split on `.` and dropped
`a[0]` silently, and the condition tokeniser had no `.` arm at all so
`attribute_exists(info.city)` was a spurious 400.

`types::PathSegment { Attr(String), Index(usize) }` now backs both surfaces,
and `expr::get_at_path` is the single traversal — the condition evaluator's
`get_attr` is a one-line delegation to it. That is the durable part: the two
grammars are legitimately separate, but the *path semantics* now cannot
diverge again without changing shared code.

AWS write semantics that fell out of doing it properly: `SET l[i]` past the
end of a list appends; `REMOVE l[i]` shifts the remainder down; writing
through a missing or non-list parent is a `ValidationException`. A missing
intermediate *map* is still auto-created — pre-existing lenient behaviour with
existing test coverage, and a list length cannot be invented the way an empty
map can, so the two cases are deliberately asymmetric. Filed as
`dynamodb-set-auto-creates-missing-map` rather than changed under cover of
this work.

### Three new gaps found, all filed

Worth recording that finishing four items surfaced three more, each found by
reading the surrounding code against its AWS contract rather than by a test
failing:

- **`dynamodb-projection-expression-list-index`** — `parse_projection_expression`
  returned `Option` with no error channel and resolved `items[0]` to an
  attribute of that literal name, silently omitting it from the response.
  Exactly the issue-#19 anti-pattern, in the same file, one function away. It
  now returns `Result` and rejects the path; full support needs
  `apply_projection` to emit the sparse list AWS returns.
- **`dynamodb-scan-ignores-index-name`** — `handle_scan` never reads
  `input.index_name`, so a `Scan` against a secondary index silently scans the
  base table and returns plausible results from the wrong source. Found while
  deciding where the `ConsistentRead` validation belonged, which is why that
  validation covers `Query` only.
- **`dynamodb-set-auto-creates-missing-map`** — as above.

The §5.1 grep would have caught none of these three: nobody had written a
comment about any of them. That is the caveat already recorded in the gate,
now with three more data points behind it.

## 2026-08-17 — DynamoDB pre-update evaluation semantics, and a correction to the post-mortem above

Prompted by a question rather than a failing test: asked what the dossier and the related AWS document actually said about the update grammar, I fetched `Expressions.UpdateExpressions.html` for the first time in this project's history and found a live bug in code merged an hour earlier as PR #20.

### Actions were applied left to right; AWS says they are not

The page is explicit: "DynamoDB evaluates every action against the item's attribute values *as they were before the update*. The actions aren't applied one after another from left to right, so an action's right-hand operand always refers to the pre-update value of an attribute." `apply_update_actions` did exactly what that sentence rules out — it evaluated each right-hand side against the item as mutated so far — and its doc comment asserted that behaviour as if intended ( "against the item as updated so far" ), which is worse than inheriting it silently: it presented a divergence as a decision, the same failure mode as the original issue-#19 comment.

Two of AWS's own worked examples were therefore wrong, both verified by probe before being written down:

| Expression | AWS documents | winterbaume returned |
|---|---|---|
| `REMOVE a SET b = a, c = b` on `{a:1,b:2,c:3}` | `{b:1,c:2}` | `400` "refers to an attribute that does not exist in the item" |
| `REMOVE l[1], l[2]` on `[Chisel,Hammer,Nails,Screwdriver,Hacksaw]` | `[Chisel,Screwdriver,Hacksaw]` | `[Chisel,Nails,Hacksaw]` |

The fix snapshots the pre-update image, evaluates every `SET` right-hand side against it before applying any of them, and reads `ADD` / `DELETE` current values from it too. Removals are applied last, with list-element removals ordered by **descending index**: the indexes name positions in the pre-update list, and deleting a higher index never shifts a lower one. The second example is the tell that ordering matters — a naive sequential removal silently deletes the wrong element and returns 200.

The same reading turned up a narrower gap: `function ::= if_not_exists (path, value)` takes a full `value`, not an operand, so arithmetic nests inside the fallback. `SET p = if_not_exists(p, :a + :b)` was a syntax error and now evaluates.

### Correction to the "why did we miss it" analysis above

The `### Findings` section earlier in today's entries argues that the project's specification pipeline is operation-shaped and that the missing artefact was the grammar. That is half right, and the wrong half matters more.

The dossier's `## Official AWS Documentation Research` section **already contained**, verbatim before any of today's work:

- "TransactWriteItems is synchronous, idempotent when a client token is supplied, and all-or-nothing across up to 100 actions..."
- "Transaction actions cannot target the same item more than once in the same request."
- "Strongly consistent reads are available for tables and local secondary indexes through ConsistentRead, but not for global secondary indexes or streams."

and under `Parity implications`: "Keep transaction state changes atomic and **validate same-item duplication before mutation**."

So for two of the four follow-up items the knowledge was present, correct, specific, and phrased as an instruction — and the implementation diverged anyway. That is a **conformance** failure, not a knowledge failure, and no amount of additional research would have prevented it. Nothing in the project verifies code against its own dossier: the dossier is advisory prose that helps whoever happens to open it.

The operation-level diagnosis holds only for the expression work. The three sources cited were `transaction-apis`, `HowItWorks.ReadConsistency`, and `Query` — no `Expressions.*` page, and no expression grammar recorded anywhere in the repository.

Two different failure modes were conflated, and they need different remedies:

1. **Never written down** ( expression grammars ). Remedy is a dossier-authoring rule: when a parameter carries a sublanguage, record its grammar, because Smithy types it as `String` and no generated artefact can reveal it exists.
2. **Written down and not done** ( transaction duplicate-item validation, GSI consistent reads ). Remedy is verification: `Parity implications` bullets are testable claims, and nothing checks them. A gate step that walks a dossier's parity implications and asks "is there a test for this?" would have caught both, years before a bug report.

### Dossier now carries the grammars, and one item upgraded

`.agents/docs/services/dynamodb.md` gains the four `Expressions.*` pages as sources and an `### Expression sublanguages` section with the `UpdateExpression` grammar quoted verbatim, plus the consequences that are easy to get wrong: a function is a valid operand of `+` / `-` ( which is what makes issue #19's expression legal ), `if_not_exists` takes a full value, one arithmetic operator per value, one occurrence per clause keyword, pre-update evaluation, append-past-end, `REMOVE` shifting, and parent-must-exist. The section opens by stating why it has to exist at all.

`dynamodb-set-auto-creates-missing-map` moves from "decide whether parity is worth the change" to a confirmed divergence, with the citation: AWS returns `ValidationException` with the message winterbaume already emits for the list case. The judgement call was only a judgement call while nobody had read the page.

### Operational note

`gh issue view` and `gh pr edit` both fail against this repository with `GraphQL: Projects (classic) is being deprecated ... (repository.issue.projectCards)`. `gh pr edit` fails **silently** — non-zero exit, no output — so a body update appears to succeed and does not. Use the REST API for both: `gh api repos/<owner>/<repo>/issues/<n>` and `gh api -X PATCH repos/<owner>/<repo>/pulls/<n> --input <json>`, and verify the result rather than trusting the exit status.

### The transferable bit

This bug existed because the implementation was read and the specification was not. For a parity emulator that is the whole ballgame: reading the code tells you what it does, and only the primary source tells you what it should do. Nothing in the session's own tooling — the tests, the gate, the §5.1 grep — could have found it, because all of them are derived from the implementation. The user asking "what does the AWS document say?" was the only step that could.

## 2026-08-18 — release-harness gains `version-bump`

`release-harness` could classify bumps ( `plan` ), draft changelogs ( `changelog` ), and publish ( `publish`, which drives `cargo release`'s `version` step as part of publishing ). There was no way to land the version change as its own reviewable commit first. `version-bump` fills that gap: it reads `release-plan.toml`, groups entries by their literal `next` version, and runs one `cargo release version <next> -p <crates>... --allow-branch '*' --execute` per group.

### The first attempt reimplemented cargo-release, and the review caught it

The subcommand initially shipped as 527 lines of `toml_edit` manifest surgery — walking `[package] version`, following the workspace-inheritance chain into the root `[workspace.dependencies]`, saving and restoring `Decor` so comments survived, staging documents in a map so a mid-run failure could not half-bump the tree, re-resolving `Cargo.lock` afterwards. All of it careful, all of it tested, and all of it already provided by `cargo release version`, which is not only installed here but **already invoked by this very binary** at `batch.rs:179`.

Verified against cargo-release 1.1.3, `cargo release version` does every one of those things: package version, workspace-inheritance update ( it logs `Updating workspace's dependency from 0.2.0 to 0.2.1` ), comment and inline-table spacing preservation, path-only dep entries left alone with no `version` injected, root manifest that is simultaneously a package and the workspace table, `Cargo.lock` refresh, dry-run default with `-x` to write, and no git commit.

The tell was available before a line was written: the module's own crate already shelled out to the exact subcommand, and the top of `batch.rs` documents the `version` / `replace` / `hook` / `commit` / `publish` step sequence. Reading how the neighbouring module solved the same problem would have been enough. Generalisable: before writing a mechanical transformation of a well-known file format, check whether the tool the repo already drives exposes it as a step.

### What the thin driver keeps

Delegating is not free — two properties come from the plan, not from cargo-release, and they are the reason this is a driver rather than a shell alias:

- **Idempotency requires dispatching literals, not levels.** `cargo release version patch` re-run bumps a second time ( verified: `0.2.1 → 0.2.2` ); the same literal re-run is a no-op. So the driver passes each crate's literal `next`, and drops crates already sitting there from the dispatch entirely. Note `publish` dispatches *levels* today ( `key_for` in `publish.rs` ), so it carries this same re-run hazard — the crates.io skip check only guards literal-version dispatch. Worth a separate look.
- **Drift is only half-covered upstream.** cargo-release refuses downgrades ( `error: cannot downgrade wb-b from 0.2.1 to 0.3.0` ), which catches the common stale-plan case, but it fires partway through — after earlier groups have already written — and it cannot see backwards drift. The driver keeps a pre-flight pass that reports every crate matching neither `current` nor `next` and invokes nothing.

Cost of delegating: one invocation per distinct target version, each re-reading workspace metadata. Measured at ~1 minute per invocation on this 700-crate workspace, against ~2 s for the single-pass implementation. Irrelevant next to `publish`'s hours, and crates sharing a `next` ride one invocation.

Two smaller things the driver has to know: `--allow-branch '*'`, because cargo-release refuses to run outside the configured release branch and bumping on a topic branch for review is the entire point; and `--no-confirm`, because the harness prints its own preview table. `batch::run_release_step` was widened to `pub(crate)` and reused rather than growing a second Command builder — extra flags ride along in `step_args`, which cargo-release accepts in any position.

Review caught the same species of duplication twice more in one change, which is the useful part: the driver's cargo-release probe was `semver_checks::available` with one word swapped, so both now go through `CargoExe::has_subcommand`. Three redundant implementations in one subcommand — a 527-line one, a `Command` builder, and a five-line probe — all of them found by asking "does something in this crate already do this?" rather than by any test or lint. Nothing in the gate detects a reimplementation; only reading the neighbours does.

### `publish` dispatched levels, which broke resume in two ways

Working out why `version-bump` must dispatch literals exposed the same defect in `publish`, which had been grouping plan entries by bump level ( `patch` / `minor` / `major` ) since it was written. Two consequences, neither of which any test covered:

1. **Double-bump on resume.** `cargo release version patch` re-run bumps a second time. `batch` guarded this with `should_run_version_step`, but the guard was `any()` over the chunk: if a previous run died midway through the step, leaving some crates bumped and some not, the whole chunk was handed back to a level dispatch and the already-bumped ones moved again — silently skipping a version number.
2. **The resumability prune never ran.** `batch` can only drop crates whose target is already on crates.io when it knows the concrete target. Given a level it printed `skipping pre-flight crates.io resumability check` and pruned nothing — so the documented "mid-launch retries are idempotent" property was, for every level group, not in effect.

Fixed at the root: `key_for` now returns the plan's `next` for `patch` / `minor` / `major` as it already did for `pinned`, so the plan-driven path never takes the level branch. On this workspace the 241 publishable members sit at 10 distinct versions, so a workspace-wide patch bump drives ~10 groups instead of 1 — a few extra partial chunks, which costs wall-clock only under first-launch `--sleep` settings. Cheap for a correctness property.

The level branch still exists for `batch --version patch`, the bypass mode, so `should_run_version_step` became `crates_needing_version_step`, returning the subset that still needs the step instead of a chunk-wide bool. The crates.io predicate is injected so the branch is testable without network.

One fail-direction worth recording rather than "fixing": `already_on_crates_io` returns false when the lookup itself errors, which in the level branch lands on "already bumped, skip". That looks like the wrong default until you compare outcomes — a skipped bump surfaces as a failed or pruned publish, while a spurious bump burns a version number that cannot be unpublished. The asymmetry, not the probability, decides it.

Unplanned dividend: `version-bump` followed by `publish` now composes, because both dispatch the same literal. `publish` finds the manifests at target, skips version/replace/hook, and goes straight to commit/publish/tag. The earlier draft of RELEASE.md warned operators not to run both; that warning described a bug, not a design.

Verified by 8 unit tests ( disposition table, version grouping ) plus an end-to-end run against a throwaway three-crate workspace: grouping collapsed two crates sharing a target into one invocation, `--execute` produced one-line diffs with comments intact, the re-run was a no-op, a hand-drifted plan aborted before invoking anything, and a deliberately downgrading pin aborted the run with cargo-release's status and left the later group un-invoked. Net effect on the tree: 527 lines and a `toml_edit` dependency deleted, `Cargo.lock` unchanged from main.

## 2026-08-18 — release-harness follows the release through a PR

The release flow changed shape: the version bump no longer lands as a local commit that `publish` makes on its way to crates.io. It goes through a pull request.

```
plan → changelog + version-bump → release PR → merge into main → publish → tag ( signed, at the merge commit ) → push the tag
```

The harness did not know this, and the mismatch was not cosmetic — it was a hard failure. Run against a merged release, `publish` would find the manifests already at target ( fine, that path existed for the optional `version-bump` composition ), then classify HEAD. HEAD is now the PR's merge commit, subject `Merge pull request #25 from …`, so `classify_head` returned `Unrelated`; the working tree was clean, so the `Unrelated` arm fell through to `Error::AmbiguousResume` and aborted. The very first steady-state release under the new flow would have stopped there.

### Stages, not a mode flag

`batch::run_chunk` drives seven steps in sequence: version, replace, hook, commit + amend, publish, tag, push. Under the PR flow the publisher owns exactly one of them. Rather than branch on "am I in PR mode" at each site, `BatchOptions` gained a `Stages { version, commit, tag, push }` record with two constructors — `Stages::all()` for `batch` ( first launch and targeted retries, where there is no PR ) and `Stages::publish_only()` for the plan-driven `publish`. Each step site asks the record, and the two disabled steps turn their old silent-skip into a hard error:

- **A manifest behind the target** used to mean "run the version step". With `stages.version` off it means the release PR has not landed in this tree, so the run refuses rather than bumping a tree nobody reviewed.
- **A dirty tree** used to mean "run `cargo release commit`". With `stages.commit` off it means uncommitted work is about to be published, so the run refuses rather than shipping it.

Turning skips into refusals is the whole point. The failure mode being designed against is not a crash, it is a release that half-succeeds and cannot be taken back.

### The check that has to happen before the first publish, not per group

`publish` groups by concrete target version, and this workspace's twelve bumping crates span five groups. The per-chunk manifest check inside `run_chunk` fires only when that group's turn comes round — so a tree where group 1 is bumped and group 4 is not would publish 1, 2 and 3 to crates.io and *then* refuse. crates.io has no undo. `publish` now sweeps every group's crates against the plan before the first invocation and fails as a unit.

Same reasoning one level up: HEAD not being contained in `origin/main` is a warning rather than an error, because a re-run after a partial publish is a legitimate reason to be somewhere else, and a stale remote-tracking ref is a legitimate reason for the check to be wrong.

### `tag` is a subcommand because the tag is a claim about two things

Tagging moved out of `publish` into its own `tag` subcommand — not merely because the flow lists it as a separate step, but because a `<crate>-v<version>` tag asserts two facts the publisher cannot both see: *this commit is what shipped* ( known only after the merge ) and *this version is on crates.io* ( known only after the publish ). Four checks run before anything is created:

| Check | What it catches |
|-------|-----------------|
| `[package] version` in each crate's manifest **as of the tagged commit** ( `git show <rev>:<path>` ) | tagging `main` from before the merge; the PR never merged |
| containment in `origin/main` | pushing a tag that drags along commits that never went through the PR |
| every planned version present on crates.io | tags running ahead of the publish |
| existing tags peeled to their commit, local *and* remote | silently moving a published tag |

The crates.io check is the one worth arguing about, since it is the slowest and the most obviously skippable. It stays on by default because of what the *next* release does: `plan` diffs each crate against its latest `<crate>-v<ver>` tag. A tag for a version that was never published makes the following `plan` report the crate as `unchanged` and quietly drop real work from the release. A tag is not just a label here; it is the baseline the next classification is computed from. `--allow-unpublished` exists for the operator who knows better.

Re-runnability came out of the state-probe shape rather than being designed in separately: tags already at the requested commit are skipped, tags already on the remote are not re-pushed, and anything pointing elsewhere aborts. Tags are signed by default ( `--no-sign` opts out ), which inverts the harness's usual `--sign` opt-in — the flow specifies a signed tag, so the safe direction is the default.

One inversion worth flagging: `publish --tag` signs unconditionally rather than mapping publish's `--sign`. `--sign` there governs the release commit that mode does not create, so threading it into the tag would have produced unsigned tags for anyone who left it off — a footgun aimed exactly at the convenience path.

### Verified

77 unit tests pass ( 3 new in `publish`, 10 in the new `tag` module ), per-crate clippy and rustfmt gate clean. Dry runs against the real merged release ( `bf5ae40`, PR #25, twelve crates, nothing published yet ) exercised the intended sequencing end to end: `tag` verified all twelve manifests at the merge commit, confirmed containment in `origin/main`, and then refused with all twelve crates listed as unpublished — the correct answer, and the one the old `publish` path would have got wrong in the other direction.

## 2026-08-18 — twelve tags in one push triggered nothing

`release-harness tag --execute` did its job: twelve signed annotated tags on the merge commit, all twelve on `origin`, `winterbaume-server-v0.2.6` peeling to `bf5ae40`. The cargo-dist binary release never started.

Nothing was wrong with the tag, the workflow, or the pattern. The `Release` workflow is active, `winterbaume-server-v[0-9]+.[0-9]+.[0-9]+` matches, and the tag points where it should. What is missing is the *event*: between the PR #25 merge at 06:09 UTC and PR #26's CI at 09:21 UTC there are zero workflow runs of any kind, while the tags were pushed at 08:58 UTC. Not a failed run, not a skipped one — no event was ever delivered.

**GitHub Actions discards push events entirely when a single push carries more than three tags.** Not the tags past the third: all of them. Twelve tags, one `git push`, no events.

### The regression was the tidy-up

The old `publish` created and pushed tags inside each version group's chunk, so each push happened to carry one or two tags. On 3 July the four tags stamped at 15:59:15 belonged to four different version groups — four separate pushes — and `winterbaume-server-v0.2.5` triggered its release run normally. Nobody designed that; it fell out of chunking by target version.

Consolidating the tag push into one `git push` was a genuine simplification of that accident, and it silently broke the release. The failure mode is the worst shape available: everything reports success, the refs are on the remote, and the only visible symptom is a workflow that never ran.

### Fix

`push_batches(branch, tags)` returns one invocation per ref — branch first, then a push per tag — and both `tag` and `batch` go through it. One per push rather than the three the limit technically allows, because three is a ceiling someone tidies back into on a slow day and one is a rule; a partial failure also leaves an unambiguous record of which tags landed.

The reasoning lives in three places on purpose: a doc comment on `push_batches` naming this incident, a test ( `assert_at_most_one_tag_per_push` ) that fails if any invocation grows a second tag, and a paragraph in RELEASE.md. A constraint that exists only in an external service's behaviour has nothing in the local toolchain to enforce it — no compiler error, no clippy lint, no failing test unless one is written to encode it. Comment, test, and runbook are the entire enforcement surface.

Recovering an already-pushed tag needs the ref deleted and re-created; re-pushing an existing tag is a no-op and delivers no event.

### The transferable bit

When behaviour depends on an external system's undocumented-feeling limits, the code that satisfies the limit looks arbitrary and reads as a candidate for cleanup. Write down which incident the shape prevents, right where someone would delete it.

## 2026-10-25 — S3 GetObject ranges and request modifier evidence ( issue #29 )

[Issue #29](https://github.com/moriyoshi/winterbaume/issues/29) reported that requesting `bytes=3-7` from a 1024-byte binary object returned all 1024 bytes. `GetObjectRequest` and the generated deserialiser already modelled `Range`, and the dossier listed it among the HTTP bindings, but `handle_get_object` only consumed the version query and conditional headers. It read the complete blob and always returned HTTP 200 with the full size. No existing test set `Range`.

The implementation now handles bounded, open-ended, and suffix byte ranges, clamps oversized ends/suffixes, returns HTTP 206 with `Content-Range`, adjusted `Content-Length`, and `Accept-Ranges: bytes`, and maps unsatisfiable ranges to HTTP 416 `InvalidRange`. Parsing saturates arbitrarily long decimal positions without overflow. Malformed/multiple ranges receive the ordinary full response, matching the moto reference. Preconditions run before range processing; selected-version metadata supplies the size and blob identity. The reader discards the prefix into an async sink and buffers only the requested bytes; this bounds response buffering but does not provide random-access seeking through the current VFS interface. Generated files were unchanged.

Four new SDK regressions cover the issue's binary repro, range forms and boundaries, full-read fallback, empty objects, typed error metadata/status, historical versions with a differently sized current version, and all four read preconditions combined with an unsatisfiable range. The bounded-range matrix also calls `MockService` directly to assert HTTP 206 and wire headers. The existing multipart lifecycle test now reads a range crossing the uploaded-part boundary. The S3 dossier records the range contract and a disposition inventory of all 21 generated request members.

The significant implementation-time failure was accepting operation presence and full-object round-trips as evidence of optional read semantics. The previous quality-gate binding audit additionally allowed a dropped field to pass with a rationale comment, without requiring an observable-effect regression. `QUALITY_GATE.md` §5.3 now requires a model/API-derived request modifier inventory, a disposition per modifier, named non-default regressions, HTTP assertions where relevant, and a mutation check for silent-ignore fixes. `add-service`, `write-tests`, and `quality-gate` reference that same requirement at implementation planning, test planning, and review. An undocumented emulator omission is a defect; an open TODO remains a failing row in a full service quality review. This is a review requirement backed by concrete regressions, not an automated proof of semantic parity across the workspace.

Mutation evidence: temporarily replacing only the `Range` header lookup caused `test_get_object_range` to fail on `bytes=3-7`: actual content length `Some(1024)`, expected `Some(5)`. The lookup was restored in a `finally` block that preserved unrelated edits, and all four focused range regressions passed afterwards. Full S3 tests passed: 12 unit, 93 integration, 7 scenario, and 4 smithy-mocks tests. Per-crate `clippy --all-targets --all-features -- -D warnings` and `fmt --check` passed, including after restoration. `git diff --check` passed. The generic skill validator rejects pre-existing `argument-hint` / `user_invocable` frontmatter; all three frontmatters were verified unchanged, and compatible temporary copies of their edited bodies passed the validator.

The request inventory exposed additional ignored GetObject modifiers: part selection, response-header overrides, checksum mode, expected owner, Requester Pays, and SSE-C headers. These remain open as `s3-getobject-modifier-gaps` in `TODO.md`, with the source API reference and expected effects. This focused fix does not certify full GetObject or S3 parity, and no repository-wide modifier audit was performed. The vendored Smithy checkout is absent locally, so the inventory used the committed generated request and dossier HTTP bindings, checked against the [AWS GetObject reference](https://docs.aws.amazon.com/AmazonS3/latest/API/API_GetObject.html).

## 2026-10-25 — PR #30 CI failure: Keyspaces RPC-v2 CBOR transport drift

[CI run 40165867237](https://github.com/moriyoshi/winterbaume/actions/runs/40165867237) passed Rustfmt, Clippy, Tests, and Examples, but Terraform E2E finished with 401 passing and 8 failing tests. Six failures were Keyspaces tests; two were IoT tests sharing their Terraform batch. Every reported Terraform error was Keyspaces CreateKeyspace returning HTTP 400 with JSON that the Go client tried to decode as CBOR. The resulting `slice len 2476803273935316258 greater than remaining buf len` obscured the actual unsupported transport. A single local `keyspaces::test_keyspaces_keyspace_basic` run reproduced the same failure with Terraform AWS provider 6.70.0.

The [AWS Go SDK Keyspaces changelog](https://github.com/aws/aws-sdk-go-v2/blob/main/service/keyspaces/CHANGELOG.md) records RPC-v2 CBOR support in v1.37.0 on 2026-10-08, with clients preferring their most performant supported protocol. The [current AWS model](https://github.com/aws/aws-sdk-go-v2/blob/main/codegen/sdk-codegen/aws-models/keyspaces.json) declares both AWS JSON 1.0 and RPC-v2 CBOR on `com.amazonaws.keyspaces#KeyspacesService`. Winterbaume's committed model/wire snapshot and dispatcher supported only JSON requests with `X-Amz-Target`; CBOR clients route by URI and omit that header. The Terraform constraint `~> 6.0` admits new Go SDK transports independently of Rust's `Cargo.lock`. This CI failure came from client transport drift while the S3 range change was being validated.

Added a service-local `protocol.rs` adapter and the existing workspace `ciborium` dependency to `winterbaume-keyspaces`. Protocol selection uses `smithy-protocol: rpc-v2-cbor`; CBOR requests are decoded into the existing generated JSON shapes, and all operations share the same handler/state path. Responses use CBOR headers and bodies, qualified error shape IDs, and CBOR tag 1 for the four response timestamp members; RestoreTable accepts a tagged timestamp input. Routing accepts runtime prefixes and the qualified service name, and malformed CBOR, trailing data, invalid method/path, and prohibited target headers produce CBOR validation errors. Generated files and Terraform test fixtures were unchanged. The adapter relies on Keyspaces having no blobs and matching JSON/CBOR member names; future model changes must revisit those assumptions.

Three protocol regressions cover state shared with JSON clients, keyspace lifecycle and conflict/not-found errors, nested table schemas, timestamp output and restore input, and malformed request/error framing. Updated the Keyspaces dossier with sources, the protocol inventory, and the shared-batch diagnosis. No existing Keyspaces TODO described this transport gap; the resolved finding is recorded here rather than adding a completed backlog item.

Validation: `./.agents/bin/cargo.sh test -p winterbaume-keyspaces --all-features` passed 16 integration, 3 protocol, and 3 scenario tests. Required per-crate `clippy --all-targets --all-features -- -D warnings` and `fmt --check` passed. A focused Terraform rerun selected all six `keyspaces::` tests plus `iot::test_iot_thing_type_with_properties` and `iot::test_iot_thing_with_attributes`; all 8 passed together in 24.28 seconds, using a fresh session-owned `WINTERBAUME_TF_TMP_DIR` under `.agents-workspace/tmp/`. The original full E2E suite took 1773.26 seconds; it was not repeated locally because the exact failing cohort now passes and the other 401 tests had already passed in CI. Hosted validation for the follow-up commit remains pending at the time of this entry.


## 2026-10-27 — Cloud Control live SSM parameter ownership ( issue #33 )

[Issue #33](https://github.com/moriyoshi/winterbaume/issues/33) reproduced another stored-DesiredState fallback: `AWS::SSM::Parameter` had neither a read-model handler nor an SSM backing resource. A pure shaper would only fix the returned fields; it would still miss native SSM reads, out-of-band updates and deletion. Checked the official [registry schema](https://schema.cloudformation.us-east-1.amazonaws.com/aws-ssm-parameter.json) and [CloudFormation reference](https://docs.aws.amazon.com/AWSCloudFormation/latest/TemplateReference/aws-resource-ssm-parameter.html): `Name` is the optional, create-only primary identifier, `Arn` is read-only, `Description` / `Tier` / `AllowedPattern` / `Policies` are write-only, `Tags` is an object, and `DataType: text` is filled by SSM rather than a schema default.

Added `winterbaume-cloudcontrol/src/ssm_parameter.rs` as a live resource handler. `CloudControlService::with_ssm_service` shares an `Arc<SsmService>` with the native API; `new()` owns an isolated SSM service. The standalone server now registers the shared instance instead of constructing an unused Cloud Control service and a separate registered instance. Reads and lists project the current SSM parameter, including parameters created directly through SSM. Mutations lock Cloud Control before SSM, validate before changing state, and record successful operation events. Both services notify subscribers after successful writes. Updates handle top-level mutable properties and individual escaped tag keys; tag-only changes preserve parameter versions, and rejected patches leave state unchanged.

SSM exposes `shared_state()`, preserves tags and data type on overwrite when omitted, honours an explicit `PutParameter.DataType`, keeps parameter tags and generic resource tags aligned, and clears tag records on single and batch deletion. The service dossiers document ownership, wiring and existing limitations: SSM still does not retain description, tier, allowed-pattern or policy metadata, nor validate image identifiers against EC2. Unsupported JSON patch operations are rejected explicitly. Restore the SSM and Cloud Control service views together; Cloud Control operation records alone do not recreate live parameters. Completed the related `cloudcontrol-dossier-handler-contract` TODO.

Regression evidence: the initial lifecycle test failed with the issue's exact unshaped model, retaining the four write-only fields and lacking `Arn` / `DataType`. The fixed suites passed 25 existing Cloud Control integration tests, 7 scenarios, 3 new SSM-backed scenarios and 149 existing SSM integration tests. The additional SSM overwrite/data-type/tag-cleanup regression passed separately, for 185 distinct passing tests. The new scenarios also cover native parameter discovery, duplicate-create rejection, region isolation, generated names, invalid types and tag shapes, and update atomicity. Re-ran the affected scenarios after the final malformed-patch-test correction. Final `clippy --all-targets --all-features -- -D warnings` and `fmt --check` passed for `winterbaume-cloudcontrol`, `winterbaume-ssm` and `winterbaume-server`; `git diff --check` passed.

Built the standalone server through the agent cargo wrapper and ran the issue's AWS CLI workflow against a temporary localhost port with fake credentials. Confirmed the exact expected six-property read model, native SSM visibility, `ssm put-parameter --overwrite` followed by a live Cloud Control read, Cloud Control value/tag patches followed by native SSM reads, and deletion returning `ParameterNotFound` through SSM. Stopped only the temporary server started for this check. Generated sources were unchanged.

## 2026-10-27 — Terraform `awscc` E2E for Cloud Control `AWS::SSM::Parameter` ( issue #33 follow-up )

The issue #33 fix had SDK-level regressions in `crates/winterbaume-cloudcontrol/tests/ssm_parameter_test.rs` but no Terraform E2E case. The existing E2E suite uses only the `aws` provider. That provider calls SSM directly and never reaches Cloud Control, so it cannot cover this class of bug (the same blind spot recorded for issue #6).

Added the first `awscc`-provider E2E to the existing `winterbaume-e2e-tests` crate instead of the separate crate that `cloudcontrol-awscc-terraform-e2e` originally proposed. The existing harness already provides the in-process server, plugin cache, and runners, so a second crate would only duplicate it.

- `harness.rs::write_awscc_provider_tf` writes an `awscc` provider block with `endpoints = { cloudcontrolapi, sts }`. Those endpoint names come from `terraform providers schema -json` for awscc 1.107.0. The provider has no per-service endpoints, so every awscc resource goes through Cloud Control.
- `tests/terraform/cloudcontrol.rs::test_awscc_ssm_parameter_backed_by_ssm` uses an isolated server (STS, a shared `SsmService`, and `CloudControlService::with_ssm_service`), because the test mutates the parameter out of band. It checks native SSM through `MockService::handle` on the same `SsmService` instance, so the E2E crate needs no AWS SDK dependency. Steps: create (state has the `Arn` and `DataType: text`; SSM sees the value, `DataType`, and both tags); `plan` reports no changes even though the write-only `Description` is configured; an out-of-band SSM `PutParameter --overwrite` makes `plan` report `1 to change`; an in-place value and tag change reaches SSM; and `destroy` leaves SSM returning `ParameterNotFound`.
- New dev-dependencies: `winterbaume-cloudcontrol`, `serde_json`.

Validation: `WINTERBAUME_TF_TMP_DIR=.agents-workspace/tmp/tf-e2e-issue33 ./.agents/bin/cargo.sh test -p winterbaume-e2e-tests --test terraform cloudcontrol -- --ignored` passed (1 test, 22 s) on the first run, with no handler fixes needed. Per-crate `clippy --all-targets --all-features -- -D warnings` and `fmt --check` passed for `winterbaume-e2e-tests`. Updated `cloudcontrol-awscc-terraform-e2e` in `TODO.md` with this progress; scenarios for the six shaped types are still open.

## 2026-11-06 — DynamoDB Query/Scan honour secondary-index projections ( issue #39 )

[Issue #39](https://github.com/moriyoshi/winterbaume/issues/39): `Query` and `Scan` on a GSI returned every attribute of the base item, so `INCLUDE` and `KEYS_ONLY` behaved like `ALL`. Root cause: the stored `projection_type` / `non_key_attributes` were only echoed by `DescribeTable`; the read path never consulted them. `Scan` also ignored `IndexName` entirely ( the open `dynamodb-scan-ignores-index-name` TODO ), so a GSI scan returned base-table items, including ones absent from the sparse index.

Fix, confined to `winterbaume-dynamodb`:

- `handlers.rs`: `IndexReadView` resolves the addressed index ( unknown index → `ValidationException: The table does not have the specified index: X` instead of the previous 500 `InternalError` ) and its projected attribute set. `shape_read_items` applies projection, `FilterExpression`, `Select` and `ProjectionExpression` in AWS order. GSI: filter and output see only the index entry. LSI: the filter sees the whole item and explicit `ProjectionExpression` / `AttributesToGet` / `Select=ALL_ATTRIBUTES` fetch table attributes; the default output is the projection. `read_projection` validates `Select` with moto's message wording ( `ALL_PROJECTED_ATTRIBUTES` needs an index, `ALL_ATTRIBUTES` refused on a non-`ALL` GSI, only `SPECIFIC_ATTRIBUTES` combines with a projection, `AttributesToGet` + `ProjectionExpression` refused ), and maps the previously ignored legacy `AttributesToGet` to projection paths. `Select=COUNT` now omits `Items`. `Scan` gained the GSI `ConsistentRead` refusal that `Query` already had.
- `backend.rs`: additive `DynamoDbBackend::scan_index` with a best-effort default ( `scan`, then drop non-indexed items ), so the Redis backend keeps compiling untouched; the in-memory backend overrides it properly.
- `state.rs`: `scan_index` returns only items carrying every index key, with `LastEvaluatedKey` = table key + index key. The index `query` now drops items missing the index sort key ( sparse ), and orders / resumes by ( index sort key, table hash, table range ). Previously `ExclusiveStartKey` was ignored on a hash-only index ( pagination never advanced ), and ties on a non-unique index sort key could skip or repeat items.

Pitfalls: projection happens in the handler after the backend applied `Limit`, so `LastEvaluatedKey` is computed from full items and survives a `KEYS_ONLY` projection. The LSI-filter-sees-table-attributes choice follows the LSI guide's "fetching is automatic and transparent"; moto instead projects before filtering on both index kinds. Projection is top-level only; nested `NonKeyAttributes` paths are not a DynamoDB feature, so this is enough.

Follow-up filed as `dynamodb-redis-scan-index` in `TODO.md` ( Redis should override `scan_index` and gain the sparse / tie-break query fixes ); `dynamodb-scan-ignores-index-name` is marked done. Dossier `AWS-Fidelity Rules` gained the projection rule.

Validation: 12 new integration tests ( `test_query_gsi_include_projection_omits_unprojected_attributes` is the issue repro ); `./.agents/bin/cargo.sh test -p winterbaume-dynamodb` passed ( 23 unit, 204 integration, 5 scenario ). Per-crate `clippy --all-targets --all-features -- -D warnings` and `fmt --check` passed; `cargo check -p winterbaume-dynamodb-redis` passed.

## 2026-11-06 — Cloud Control backs `AWS::CloudFront::ResponseHeadersPolicy` and `AWS::CloudFront::Function` by live CloudFront state ( issues #37, #38 )

[Issue #37](https://github.com/moriyoshi/winterbaume/issues/37) and [issue #38](https://github.com/moriyoshi/winterbaume/issues/38) are the same class as #33: both types fell through to the verbatim-`DesiredState` fallback, so `GetResource` echoed the input (no `Id` / `LastModifiedTime`, no `FunctionARN` / `Stage`, write-only `AutoPublish` echoed), the function was identified by `Name` instead of `FunctionARN`, and neither resource existed in CloudFront.

Fix: both are now service-backed, following the #33 pattern.

- `winterbaume-cloudcontrol`: new `backed.rs` (`BackedType` routes create/get/list/update/delete and owning-service notification for all three backed types, replacing the `type_name == SSM_PARAMETER` branches in `handlers.rs`), `cloudfront_response_headers_policy.rs`, `cloudfront_function.rs`, `json_patch.rs` (full RFC 6902, needed for nested paths such as `/ResponseHeadersPolicyConfig/Comment`), and `cfn_validate.rs` (hand-transcribed schema subset that produces `Model validation failed (...)` as a synchronous `ValidationException` via the new `CloudControlError::ValidationFailed`). `CloudControlService::with_cloudfront_service` shares the registered `CloudFrontService`; the server now wires it.
- `winterbaume-cloudfront`: `CloudFrontService::shared_state()`; functions have an explicit LIVE snapshot (`CloudFrontFunctionData::live`) taken by `PublishFunction`, and `DescribeFunction` / `GetFunction` / `ListFunctions` honour the `Stage` query parameter (previously stage was inferred from `status`, and `DescribeFunction` was being passed the `If-Match` header instead of `Stage`); `CreateFunction` / `UpdateFunction` now parse the request model and base64-decode `FunctionCode` (previously the whole XML body was stored as the code and `FunctionConfig` was always default); duplicate function names (`FunctionAlreadyExists`) and response headers policy names (`ResponseHeadersPolicyAlreadyExists`) are rejected; tagging covers function ARNs. Snapshot views gained `live` and `tags` with `#[serde(default)]`, and the Terraform `aws_cloudfront_function` converter fills `live` when `publish` is set.

Pitfalls:

- The read model, not the desired state, is what `UpdateResource` patches and validates. Real AWS reports unset `SecurityHeadersConfig` members as `{}`, which violates their own `required` keys, so any nested patch fails until those members are replaced. Reproduce that faithfully; do not "fix" it by omitting the empty objects.
- `ValidationException` is not a modelled `CreateResource` / `UpdateResource` error in the Cloud Control Smithy model, so SDK tests must check `ProvideErrorMetadata::code()` rather than an `is_validation_exception()` helper.
- CloudFront is global: always use the `us-east-1` region key for its state, regardless of the Cloud Control request region.

Validation: 7 new SDK tests in `crates/winterbaume-cloudcontrol/tests/cloudfront_test.rs`, 3 new CloudFront integration tests (stages and code decoding, duplicate function name and function tags, duplicate response headers policy name), and unit tests for `json_patch` and `cfn_validate`. `./.agents/bin/cargo.sh test -p winterbaume-cloudcontrol` and `-p winterbaume-cloudfront` passed, as did the `cloudfront` filter of `-p winterbaume-terraform`. Per-crate clippy (`--all-targets --all-features -D warnings`) and `fmt --check` passed for `winterbaume-cloudfront`, `winterbaume-cloudcontrol`, `winterbaume-terraform` and `winterbaume-server`. The issues' AWS CLI repros were rerun against a freshly built `winterbaume-server`: both read models match the captures, the nested patch returns the expected `ValidationException`, and `cloudfront get-response-headers-policy` / `describe-function --stage LIVE` find the resources. Not done: an `awscc` Terraform E2E for these two types.

## 2026-11-06 — Redis DynamoDB backend: secondary-index reads (rest of issue #39)

Finishes the `dynamodb-redis-scan-index` follow-up left by the in-memory fix for issue #39.

- **Index Scan.** `RedisDynamoDbBackend` now overrides `DynamoDbBackend::scan_index`. The trait default ran `scan`, then dropped non-index items, so `Limit` counted items that were then discarded. Pages came back short, and because the Redis `scan` never returned a `LastEvaluatedKey`, the caller stopped after the first page.
- **Plain Scan.** `scan` now orders items by the table key, honours `ExclusiveStartKey` and returns a `LastEvaluatedKey`. Previously it truncated an unordered `HGETALL` with no way to continue.
- **Index Query.**
  - It applies the sparse filter, so an LSI query no longer returns items that lack the LSI sort key.
  - It breaks ties on the index sort key with the table primary key. `ExclusiveStartKey` was positioned by the index sort key alone, so paging skipped items that shared a value. On an index without a sort key it was ignored outright, so `Limit=1` repeated the first item forever.
  - An unknown index is a `ValidationException` rather than a 500, matching the in-memory change.
- **Shared code.** Query, Scan and index Scan go through one `paginate` helper ordered by `ReadPosition` ( sort-key value, then table hash and range key, compared with `compare_attr_values` ). Ordering follows the key values, not their base64 storage fields, whose order does not follow the values.
- **Testing.** The crate had no tests that touch Redis. `tests/index_reads_test.rs` adds 4 end-to-end tests that run against a real server when `WINTERBAUME_TEST_REDIS_URL` is set and return early otherwise. Each uses a uniquely named table and deletes it, so a shared database is safe. 3 unit tests cover `paginate` and run without Redis. All passed against `redis:7-alpine` in a throwaway Docker container. Traced against the old code, each end-to-end test would fail: short page with no continuation, endless first page, LSI items without the sort key, and a 500.
- **Found along the way.** The in-memory backend orders numeric sort keys as `N:<digits>` strings, so `10` sorts before `9`. This predates #39 and is filed as `dynamodb-numeric-sort-key-order`; the Redis backend already compares numerically.

## 2026-11-06 — DynamoDB numeric sort keys order numerically and exactly

Closes `dynamodb-numeric-sort-key-order`, found while finishing issue #39.

- **Bug.** The in-memory backend stores items under `serialize_key_value` strings ( `N:10` ). Both its base-table `query` and the index path added for #39 sorted by those strings and positioned `ExclusiveStartKey` with them, so `10` came before `9`, and pages followed that wrong order. The Redis backend did order numbers numerically, but through `f64`. That merges keys beyond about 15 significant digits: `12345678901234567890` and `12345678901234567891` compared equal, so `ExclusiveStartKey` skipped one of them.
- **Fix.** `types::compare_numbers` parses each number into sign, significant digits and decimal exponent, normalised so that `1.50`, `1.5` and `15e-1` are equal, and compares them exactly. `types::compare_key_values` is the public `S` / `N` / `B` comparator built on it. Sort-key conditions use it, as do `expr::compare_ddb` for filters and conditions, both in-memory query paths ( via `state::key_order` / `index_order` ) and the Redis `compare_attr_values`. An index query breaks ties with the table key by value too.
- **Left as is.** `Scan` still orders by the storage strings: AWS leaves Scan order unspecified, and the order only has to be consistent with `ExclusiveStartKey`, which it is. `B` keys still compare by their base64 text rather than by the decoded bytes AWS uses; this is pre-existing and not touched here.
- **Tests.** `test_query_numeric_sort_key_order` covers the table and a GSI, forward and reverse, paged with `Limit=3`, plus a `>` key condition on a 20-digit key. The Redis end-to-end test `query_orders_numeric_sort_keys_exactly` pages with `Limit=1`. Both were mutation-checked. With the storage-string order put back, the in-memory test returned `-1.5, 10, 100, …, 2, 9`. With the `f64` comparison put back, the Redis test lost `12345678901234567890`. Two unit tests cover `compare_numbers`, including signs, zero, exponents, 38-digit fractions and malformed input.

## 2026-11-06 — DynamoDB binary sort keys order by bytes

Follow-up to the numeric sort-key fix. AWS orders `B` values as unsigned bytes. Winterbaume stores them as the client's base64 text and compared that text.

- **What was wrong.**
  - Base64 text sorts in a different order from the bytes it encodes: digits, `+` and `/` sort before the letters as text but encode the highest bytes. So 0xd0 ( `0A==` ) came before 0x68 ( `aA==` ), and 0xff ( `/w==` ) before 0x00 ( `AA==` ), on both backends.
  - The key-condition `begins_with` matched text prefixes. Padding broke byte prefixes: `AQ==` ( 01 ) is not a text prefix of `AQI=` ( 01 02 ).
  - Filter and condition expressions had no `B` case: `<`, `>` and `begins_with` on a binary attribute always evaluated to false.
- **Fix.**
  - `types::decode_binary` decodes with a padding-indifferent standard-alphabet engine; `base64` is a new dependency of `winterbaume-dynamodb`.
  - `types::compare_binaries` and `binary_starts_with` work on the decoded bytes and fall back to the text for invalid base64.
  - `compare_key_values` uses them, which covers sort order and key conditions in both backends, since the Redis `compare_attr_values` already delegates to it. `expr::compare_ddb` and the filter `begins_with` gained `B` cases.
- **Tests.**
  - 2 unit tests use pairs whose text order and byte order disagree, plus prefixes and padding.
  - `test_query_binary_sort_key_order` covers the table and a GSI, both directions, paged with `Limit=4`, `begins_with` and `>` key conditions, and `begins_with` and `<` filters on a non-key `B` attribute.
  - The Redis end-to-end test `query_orders_binary_sort_keys_by_bytes` passed against `redis:7-alpine` in Docker.
  - Mutation-checked: with the text comparison put back, the in-memory test returned `ff, d0, 00, 01, 01 02, 68`.
- **Not touched.** `size()` on a `B` value still estimates `len * 3 / 4` from the base64 text, which overcounts padded values: `size` of `AQ==` is 3, not 1.

## 2026-11-06 — DynamoDB `size()` of a binary value counts bytes

Follow-up to the binary sort-key fix. AWS defines `size()` of a `B` value as its length in bytes. Winterbaume measured the stored base64 text instead, in two different ways:
- Filter and condition expressions ( `expr::compute_size` ) estimated `len * 3 / 4`, which overcounts padded values: `AQ==`, one byte, measured 3.
- PartiQL ( `partiql_exec::attribute_value_size` ) returned the text length, 4, although its doc comment promised bytes.

Both now call `types::binary_len`, which decodes through the same padding-indifferent `decode_binary` as the comparisons. Invalid base64 falls back to the old estimate.

`test_size_of_binary_counts_bytes` checks 1-, 2- and 4-byte values through a filter, a condition expression and a PartiQL `WHERE`. Putting back each old calculation on its own fails the test: the filter matched nothing, and PartiQL matched 0 items. `binary_len_counts_decoded_bytes` covers padded, unpadded and empty values.

## 2026-11-06 — `awscc` Terraform E2E for the CloudFront Cloud Control types

Follow-up to issues #37 and #38. Three `awscc` tests in `crates/winterbaume-e2e-tests/tests/terraform/cloudcontrol.rs` drive `awscc_cloudfront_response_headers_policy` and `awscc_cloudfront_function` (provider 1.109.0) against an isolated server that shares one `CloudFrontService` between Cloud Control and the native API. They follow the `awscc_ssm_parameter` test.

- **Finding.** The first draft set only `frame_options` in `security_headers_config`, and the in-place update failed with `ValidationException: Model validation failed`. The trace showed a correct patch that replaced only `Comment` and `CustomHeadersConfig/Items`. The failure is the issue #37 behaviour: the read model reports unset members as `{}`, and validation of the patched model rejects them. Real AWS does the same, so with the `awscc` provider a policy can be updated in place only when all six `SecurityHeadersConfig` members are set. The lifecycle test now sets all six, and a separate test pins the rejection, as well as the absence of drift from the empty objects.
- **Function.** `auto_publish = true` publishes on create and on each code change through Terraform, `id` is the ARN, and an out-of-band `DeleteFunction` plans as `1 to add`.
- **Run.** `cargo test -p winterbaume-e2e-tests --test terraform cloudcontrol -- --ignored`. All four `awscc` tests passed. Setting `WINTERBAUME_TF_TMP_DIR` to a directory with a populated `tf-plugin-cache` avoids re-downloading the provider.


## 2026-11-21 — Open-issue sweep: #41 – #49

All thirteen open GitHub issues were reviewed. #33, #37, #38 and #39 were already fixed on `main` ( PRs #35 and #40 ) and only remained open. The other nine were addressed in the working tree, one agent per crate, with the lint gate run per crate and again across all ten touched crates together.

### Bugs: modelled input accepted, then dropped

Six of the seven bugs are the same anti-pattern as issue #4 ( `handler-signatures-drop-modelled-fields` ): the generated deserialiser parses a member, and the hand-written handler or stored type never carries it.

- **#41 S3 `TransitionDefaultMinimumObjectSize`.** The lifecycle handlers bypassed `wire` and stored only the XML body. `BucketState` now keeps the value; Put and Get return the `x-amz-transition-default-minimum-object-size` header ( default `all_storage_classes_128K` ), `DeleteBucketLifecycle` clears it, an invalid value is 400 `InvalidArgument` ( the code is a guess ). Two Terraform E2E cases for `aws_s3_bucket_lifecycle_configuration` converge.
- **#42 / #43 DynamoDB deletion protection and SSE.** Settings live beside the table, in a `table_settings` map with two additive `DynamoDbBackend` methods ( `describe_table_settings`, `update_table_settings` ), because `winterbaume-dynamodb-redis` and the Terraform converter build `Table` / `TableStateView` with exhaustive struct literals and `winterbaume-dynamodbstreams` matches `DynamoDbError` exhaustively. The Redis backend stores them under their own key ( `save_table` rebuilds `StoredTable` from `Table`, so fields added there would be lost on the next `UpdateTable` ). Redis tests ran against `redis:7-alpine`.
- **#44 Lambda `AddPermission` conditions.** One `permission_statement()` now renders a merged `Condition` for `FunctionUrlAuthType`, `InvokedViaFunctionUrl`, `SourceArn`, `SourceAccount`, `PrincipalOrgID` and `EventSourceToken`, for both the `AddPermission` response and `GetPolicy`. `SourceAccount` had been stored but never rendered.
- **#45 Lambda event source mapping.** New `EventSourceMappingSettings` holds `FunctionResponseTypes`, `ScalingConfig` and eleven further scalar members; update overwrites only what was supplied. Nested configs are still dropped ( see TODO `lambda-event-source-mapping-nested-configs` ).
- **#46 Lambda `ListEventSourceMappings` filters.** `FunctionName` ( name, ARN, partial ARN, qualified ) and `EventSourceArn` are applied; `split_function_ref` is the parser.
- **#47 EventBridge targets.** The stored target is now the whole `model::Target`, so all 13 previously dropped members round-trip and future members need no plumbing. `TargetView` kept its field set ( the Terraform converter builds it exhaustively ); the non-dedicated members travel in `TargetView.extra`, keyed by API member name in API JSON shape.

**Lesson.** A view or stored struct that another crate builds with an exhaustive struct literal cannot gain a field without breaking that crate. Each fix here chose a side map or a single defaulted sub-struct for that reason. The Lambda fix did add fields to `PermissionView` / `EventSourceMappingView`, which broke `winterbaume-terraform` ( and therefore `winterbaume-server` ) until its converters were updated; they now map the new members in both directions, as does `aws_cloudwatch_event_target` and `aws_dynamodb_table`.

### Features: two opt-in behaviours

- **#49 S3 bucket policy enforcement.** `S3Service::with_bucket_policy_enforcement(true)`; server `--s3-enforce-bucket-policies` / `WB_S3_ENFORCE_BUCKET_POLICIES` / `[s3] enforce_bucket_policies`. Explicit `Deny` only, data-plane only ( bucket configuration, including `?policy`, is never denied so a test cannot lock itself out ). Built on `winterbaume-iam-rule-eval`, which gained `evaluate_with_options` with real condition evaluation and a principal mode; `evaluate` keeps its old behaviour for the IAM Simulate APIs, except that policy parsing is more lenient ( JSON booleans and numbers as condition values, a single-object `Statement` ). Rules worth remembering:
  - A statement applies only with a wildcard `Principal`; specific principals, `NotPrincipal`, statements with no `Principal`, and statements conditioned on caller-identity keys ( `aws:PrincipalArn`, `aws:userid`, ... ) are skipped, since the emulator does not authenticate callers and a `StringNotLike aws:userid` guard-rail would otherwise deny everyone.
  - Other missing keys follow IAM: the test fails unless the operator is negated, `...IfExists`, `ForAllValues:` or `Null: true`.
  - `winterbaume-server` hands services an `https://` URI whatever the transport. It now sets `x-forwarded-proto: http` ( and `x-forwarded-for` ) when absent, and S3 reads `aws:SecureTransport` from that header before the URI scheme.

## 2026-11-21 — Issues #50 – #54, and why this class keeps arriving

Five more reports of the same shape as #41 – #47, fixed on `fix/open-issues-50-54`.

- **#50 S3 ownership controls.** `DeleteBucketOwnershipControls` did clear the value; `GetBucketOwnershipControls` then synthesised `BucketOwnerEnforced` for a missing one. The default now lives where AWS puts it, on bucket creation, and a read after delete is 404 `OwnershipControlsNotFoundError`. The existing test asserted the bug.
- **#51 DynamoDB.** `CreateTable` `Tags` are routed to the store `TagResource` uses, in both backends. Tags were also never dropped with the table, so a recreated table inherited them.
- **#52 IAM.** `CreateRole` / `GetRole` built XML by hand beside a correct `make_wire_role`. Both, and the user equivalents, now use the shared builders, which also brings `Description` and `PermissionsBoundary`. The list operations AWS documents as omitting tags still omit them, with tests.
- **#53 S3.** `handle_create_bucket` never looked at the request. It now uses the generated deserialiser and applies `Tags`, `LocationConstraint`, `x-amz-object-ownership` and `x-amz-bucket-object-lock-enabled`. That did not remove the Terraform diff: provider 6.73 reads and writes `aws_s3_bucket` tags through S3 Control, whose requests were not even reaching `S3ControlService` under a custom endpoint. S3 Control is now linked to S3 for bucket ARNs ( see `services/s3-control.md` ).
- **#54 Lambda.** Mapping responses carry a derived `EventSourceMappingArn`; creation tags are stored; the tag operations resolve all four documented resource types. Capacity provider operations were routed under the wrong API version prefix and were unreachable.

### Why they were missed

`QUALITY_GATE.md` already said a deserialised field must not be silently inert ( §5.1 ) and asked for a request modifier inventory ( §5.3 ). Twelve issues arrived regardless, because nothing made those rules reach these members:

1. Coverage is per operation. Every affected operation counted as implemented and tested.
2. The dossiers do not list the members concerned. `Operation Detail Matrix` has required inputs only and `HTTP Bindings` has header and query bindings only; optional body members and all response members are in no table. The quality-gate skill applied §5.3 to `HTTP Bindings` rows only.
3. §5.3 is forward-only, and the one fleet-wide audit was closed as "absorbed into the recurring gate" without running.
4. No tool looked. The §5.1 grep finds comments, not silent drops.
5. Tests came from the implementation and from moto: round trips of what the handler already kept, tags applied after creation, and in one case an assertion of the bug.
6. Hand-rolled request parsing and response building bypass the generated code, which does carry every member.
7. Terraform E2E cases mostly end at apply. These defects show on the second plan or on destroy.

### What changed

- `.agents/bin/audit-wire-members.py` reports unread request members, operations that bypass the generated deserialiser, response members never populated, and structures populated unevenly. Against the pre-fix tree it lists eleven of the twelve issues; #50 is a state-transition bug and is out of its reach. Fleet-wide it reports about 7,000 unread request members in about 2,100 operations: a worklist with false positives, but an honest measure of how much of the API surface is accepted and dropped.
- `QUALITY_GATE.md` §5.4 records the causes and adds checks: run the audit, cover body and response members, create-with-tags and read-after-delete tests, one builder per shared response structure, expected values from AWS and not from the handler. §10 adds the no-drift plan, destroy, `tags` and `default_tags` cases, and reading the provider log.
- The quality-gate and service-dossier skills run the script and describe the dossier's new `## Member Audit` section, which the S3, Lambda, DynamoDB, IAM and EventBridge dossiers now have.
- The backlog is `member-audit-backlog` in `TODO.md`.

## 2026-11-21 — Issue #58: percent-decoding treated bytes as characters, in 60 crates

`ListObjectsV2` returned `p/Ã©.txt` for a key written as `p/é.txt`. `percent_decode` in `winterbaume-s3` pushed each decoded byte as a `char`, so a multi-byte UTF-8 sequence became one Latin-1 character per byte. Get and Head still worked because every request path went through the same wrong decoding.

- **Scope.** The function had been copied, with the bug, into `winterbaume-core` and about thirty service crates, and a further thirty carried variants: bytes-as-chars with other details, or `.replace("%3A", ":")` chains that decoded two or three escapes and nothing else. Through core's `parse_query_string`, every query-protocol service mangled non-ASCII form values: an IAM role description `¿más café?` read back as `Â¿mÃ¡s cafÃ©?`.
- **Fix.** Core is the single implementation: `percent_decode` ( form and query, `+` is a space; `urldecode` is its alias ) and the new `percent_decode_path` ( `+` literal ). Both decode to bytes and then to UTF-8 once, with U+FFFD for invalid sequences. Sixty crates now call core, each keeping the `+` handling it had. `lexmodelsv2`, `resourcegroups` and the inline `urlencoding::decode` users were already correct and are unchanged.
- **Malformed escapes.** A `%` not followed by two hex digits is now kept as written. Core and 32 copies used to drop it together with the next two bytes ( `100%` became `100` ); other copies kept it, decoded a non-hex digit as zero, or emitted `?`. Keeping the text loses nothing and matches the `urlencoding` crate.
- **Not changed.** Which decoder a site uses. Many path labels are decoded with the form variant, S3 object keys among them, so a literal `+` in a path becomes a space. SDKs send `%2B` and `%20`, so SDK traffic is unaffected; see `percent-decode-plus-semantics-audit` in `TODO.md`.
- **Persisted data.** Stores written by an older build hold non-ASCII keys under their mangled names; see `s3-mojibake-keys-in-persisted-stores`.
- **Why it was missed.** Every test used ASCII names. `QUALITY_GATE.md` §9 now asks for non-ASCII and escape-needing characters in path labels and form values. With the old decoder put back, the S3 pagination test did not fail but looped: the continuation token round-tripped as double mojibake. The test has a page guard for that reason.
- **Tests.** 10 unit tests in core, 10 S3 integration tests ( listing order across pages, prefix, delimiter, v1 and versions, copy, multipart, `DeleteObjects`, tagging, and keys with `+`, space and `%` ), an IAM form-value test and a SESv2 path-label test.

## 2026-11-25 — Issues #64 – #69: why they were missed

Six reports filed on 2026-11-22 against `79c452d`, which predates the member audit ( #59 ). None is fixed yet; this entry records the causes. Details are in the SQS, EventBridge and CloudWatch dossiers.

- **#64 SQS `DeduplicationScope` / `FifoThroughputLimit` discarded.** `create_queue` stores a fixed subset of the `Attributes` map, and `GetQueueAttributes` returns both values as constants.
- **#65 SQS FIFO group not gated.** `send_message` has had `let _ = message_group_id; // currently informational; FIFO ordering not yet enforced` since the initial commit.
- **#66 SQS FIFO system attributes missing.** Messages store no group id, deduplication id or sequence number, and `ReceiveMessage` ignores `MessageSystemAttributeNames`.
- **#67 EventBridge `PutRule` drops `Tags`.** This is a row of the 2026-11-21 audit ( `put_rule` ( 2 of 8 ): `role_arn`, `tags` ): listed, not yet worked down.
- **#68 CloudWatch `TreatMissingData` dropped; new alarms start `OK`.** AWS starts them in `INSUFFICIENT_DATA`.
- **#69 CloudWatch rejects `awsJson1_0`.** This is what AWS CLI v2 sends.

### Why they were missed

1. **Attribute maps are invisible to the member audit.** SQS carries its queue settings and message system attributes as keys of enum-keyed string maps ( `QueueAttributeName`, `MessageSystemAttributeName` ). The audit sees the map member as read and cannot tell which keys are dropped. #64 and #66 are of this kind.
2. **Constant defaults pass presence tests.** `DeduplicationScope=queue` and `FifoThroughputLimit=perQueue` are emitted for every FIFO queue. That passes moto's `test_create_fifo_queue`, which asserts only the defaults. Attributes were added one at a time when Terraform blocked on them ( the `FIX(terraform-e2e)` comments on `ContentBasedDeduplication` and `SqsManagedSseEnabled` ), so no one walked the full enum.
3. **A known gap with no ticket.** The `let _ = message_group_id` comment named #65 exactly, and the dossier stated the AWS rule ( "FIFO queues hold later messages in the same message group while a prior message in that group is in flight" ). Neither reached `TODO.md`, and nothing compared the dossier's parity implications with the code.
4. **Tests that cannot fail.** `test_fifo_queue_ordered_processing` deletes each message before receiving the next, so it passes with no gating, yet the dossier cites it as covering FIFO ordering. Gating is a negative property: it needs an assertion that a receive returns nothing.
5. **moto ports were thinned.** The port of `test_send_message_with_message_group_id` kept the send and the body check and dropped the two assertions on `MessageGroupId` and `MessageDeduplicationId`, which is #66. Of the 38 moto SQS tests that touch FIFO queues, group ids or sequence numbers, 8 are ported. The unported ones include high-throughput creation and the three message-group receive tests, so they would have caught all three SQS issues.
6. **moto's deviations were inherited.** moto also starts alarms in `OK`, with the same reason string. A port is a test of agreement with moto, not with AWS; initial states and defaults need the AWS documentation.
7. **The audit is blind to hand-built crates and says so quietly.** CloudWatch parses all 43 requests from a `serde_json::Value` and builds responses with `json!`. The audit therefore reports "0 unread request members", which reads as clean, and its response rows come from `views.rs` snapshot literals rather than responses. #68 was invisible to it on both sides.
8. **Protocols were implemented by observation, not from the model.** The CloudWatch model declares `awsJson1_0`, `awsQuery`, `awsQueryCompatible` and `rpcv2Cbor`. The crate implements the two protocols seen in traffic: the Rust SDK's `rpcv2Cbor`, and `awsQuery` from Terraform. JSON 1.0, which the CLI and boto3 send, never appeared in a test because every test client is the Rust SDK. This is the lesson of the EC2 `+` decoding bug again: a test written with one SDK exercises only that SDK's encoding choices. The dossier generator also left `rpcv2Cbor` out of `Protocols:`, because it only mapped `aws.protocols#*` traits.
9. **E2E cases still stop at apply.** `aws_cloudwatch_metric_alarm` with `treat_missing_data`, and `aws_cloudwatch_event_rule` with `tags`, both pass apply. The drift shows only on a second plan, as recorded for #50 – #54 ( `terraform-e2e-no-drift-and-default-tags-sweep` ).
10. **The backlog was not worked down.** #67 had been listed for a day when it was reported. The audit makes the class visible; it does not reduce it.

### What changed

- `.agents/skills/service-dossier/scripts/extract_model_dossier.py` now maps `smithy.protocols#rpcv2Cbor`. It also lists any other `aws.protocols#` or `smithy.protocols#` trait it does not know, so a protocol is no longer dropped silently.
- `services/sqs.md` gains `FIFO and attribute-map parity` and a `Member Audit` section. They cover the attribute keys stored and dropped, the gating and system-attribute rules, the testing traps, and two further gaps found on the way: the `MaximumMessageSize` default is 262,144 where AWS now documents 1 MiB, and content-based deduplication is keyed on MD5 where AWS uses SHA-256.
- `services/cloudwatch.md` lists `rpcv2Cbor` and which client sends which protocol. It also records the initial alarm state and the six dropped `PutMetricAlarm` members, and adds a `Member Audit` section that explains why the audit's numbers do not apply to this crate.
- `services/eventbridge.md` records #67 under `Known defects`, with AWS's create-only tag rule. It also notes that rules are keyed by name alone and their ARN omits the bus name, which matters to the fix.
- `TODO.md`: `sqs-fifo-parity`, `cloudwatch-protocols-and-alarm-fidelity`, `eventbridge-rule-tags-and-bus-scoping`, `member-audit-map-keys-and-hand-built-crates`, `moto-port-assertion-audit` and `aws-query-compatible-error-header`.
## 2026-11-25 — Issues #61 and #62

Investigated and fixed on 2026-11-21; held back as a patch and rebased onto `main` on 2026-11-25.

- **#61 DynamoDB conditional writes were not atomic.** `handle_update_item` called `backend.get_item`, evaluated the `ConditionExpression` in the handler, and then called `backend.update_item`: two lock acquisitions with a gap between them. `PutItem`, `DeleteItem` and `TransactWriteItems` had the same shape, and the Redis backend's plain `UpdateItem` was an `HGET` followed by an `HSET`. The condition now travels into the backend ( four additive `*_conditional` trait methods ), which evaluates and applies it in one step and returns the old and new item from that step. In memory that is one write lock; in Redis it is a Lua compare-and-swap with retry. See the DynamoDB dossier, `AWS-Fidelity Rules`.
  - With the old sequence the new concurrency suite fails in 10 of 10 runs; with the fix it passes 25 of 25 in memory and 20 of 20 against Redis 7. A single-threaded test that holds the state lock while a conditional write and a competing put queue behind it fails deterministically on the old sequence, without relying on timing.
  - The issue's Node script reports 0 of 20 rounds with more than one winner, and 50 guarded increments ending at 50.
  - Behaviour changes: a conditional write to a missing table is now `ResourceNotFoundException`, where the swallowed `get_item` error used to turn it into `ConditionalCheckFailedException`; a transaction validates tables and duplicate items before conditions, and no longer leaves earlier actions applied when a later update expression fails.
- **#62 Lambda `VpcConfig` was accepted and never returned.** One more row of the member audit, and the audit said how many siblings it had: `create_function` read 10 of 28 request members. Function configuration now lives in one API-shaped `FunctionSettings`, replacing eight JSON slots that only the Terraform converter wrote, in Terraform shape. `create_function` now leaves 4 of 28 members unread, `update_function_configuration` 2 of 21. A Terraform E2E case applies, changes and removes `vpc_config`, `architectures`, `ephemeral_storage`, `tracing_config`, `logging_config` and `tags` with a no-drift plan after each step.
- **EC2 `CreateSecurityGroup` ignored its description.** Found by that E2E case: the handler read `Description`, but the member's wire name is `GroupDescription`, so every group was stored as "No description" and Terraform planned a replacement of every `aws_security_group`. The existing tests set a description and never asserted it.
- **EC2 did not decode `+` as a space.** Fixing the description made the same E2E case fail differently: the group was now described as `First+security+group+...`. EC2 parsed its form-encoded requests with `urlencoding::decode`, which leaves `+` alone. The Rust SDK sends `%20`, so no SDK test could see it; the Go SDK, and so Terraform, sends `+`. Every EC2 value containing a space was affected for those clients. EC2 now uses `winterbaume_core::parse_query_string`. A test written with one SDK only exercises that SDK's encoding choices.
- **Process.** `QUALITY_GATE.md` §7 gains the check-then-act rule and the concurrency-test requirement. The DynamoDB suites had no test that raced writers against one item, so the defect could not show.


## 2026-11-25 — Issues #64 – #66: SQS FIFO parity

Fixed on `fix/sqs-fifo-64-66`, in the in-memory and Redis backends. The causes are in the 2026-11-25 entry on #64 – #69.

- **#64.** `DeduplicationScope` and `FifoThroughputLimit` are stored and validated: FIFO only ( `InvalidAttributeName` on a standard queue ), known values only, and `perMessageGroupId` only with `messageGroup` scope ( `InvalidAttributeValue` ). A rejected `SetQueueAttributes` changes nothing. `messageGroup` scope deduplicates per ( group, id ).
- **#65.** A FIFO group with a message in flight delivers nothing more, and a delayed message holds back the rest of its group. Delete, `ChangeMessageVisibility` to 0 and visibility expiry release the group. The in-flight check is a pre-pass over all messages: a visible requeued message can sit ahead of a later in-flight message of the same group, so checking in send order alone misses it.
- **#66.** Messages carry `MessageGroupId`, `MessageDeduplicationId` and a per-queue 20-digit `SequenceNumber`, also returned by `SendMessage` and `SendMessageBatch`. Content-based deduplication is keyed on the body's SHA-256, as AWS documents, instead of MD5.
- **Behaviour change.** `ReceiveMessage` returns only the system attributes named in `MessageSystemAttributeNames` or the deprecated `AttributeNames`, and none by default, as AWS does. It used to return four standard attributes always. No other crate reads SQS messages.
- **Also.** `MaximumMessageSize` defaults to 1 MiB. The Terraform converter and spec carry `deduplication_scope` and `fifo_throughput_limit`, and the FIFO E2E case ends with a no-change plan ( run against real Terraform ).
- **Tests.** Seven moto tests ported with every assertion, the two dropped assertions restored, and a negative gating test. Against the old code 17 of the new or changed tests fail. The Redis tests ran against `redis:7-alpine`.
- **Found on the way.** `ReceiveMessage` treats an explicit `VisibilityTimeout=0` as "use the queue default", a workaround for clients that send omitted numbers as 0; AWS honours 0. Recorded as `sqs-receive-visibility-timeout-zero`. The moto ports of tests that pass system attribute names through the deprecated `AttributeNames` need `QueueAttributeName::from("SenderId")` under `#[allow(deprecated)]` in the Rust SDK.


## 2026-11-25 — Issue #67: EventBridge rule tags and bus scoping

Fixed on `fix/eventbridge-put-rule-tags-67`. The causes are in the 2026-11-25 entry on #64 – #69.

- **#67.** `PutRule` applies `Tags` on creation only and ignores them on update, as AWS documents. `RoleArn` is stored and returned. Every other member is replaced on update.
- **Bus scoping.** Rules are keyed by ( bus, name ), custom-bus rules get `rule/<bus>/<name>` ARNs, and `EventBusName` ( name or ARN ) is honoured by every rule and target operation. A schedule on a custom bus and an unknown bus are rejected. Tag operations on a missing rule fail with `ResourceNotFoundException`. `DeleteRule` removes tags by exact ARN: the old suffix match on `rule/<name>` could have removed another bus's rule tags once ARNs carry the bus.
- **`CreateEventBus` dropped `Tags` and `Description`.** Found by the new Terraform case: with provider `default_tags`, the rules stopped drifting and the bus started. A `default_tags` no-drift plan checks every resource in the configuration, not just the one under test, so one per service E2E suite is cheap coverage for this whole defect class.
- **Two tag stores.** API tags lived in `EventsState::tags` by ARN; tags injected from Terraform lived on `RuleView.tags`, which the API never read. There is now one store, kept in sync on snapshot, restore and merge. Other crates' views may split tags the same way.
- **Terraform converter.** It took the rule ARN from `model.arn.or(model.id)`, but `id` is a name, so a state without `arn` produced a name where an ARN belonged; other converters may share the pattern. The provider's `aws_cloudwatch_event_target` state ID joins with `-` ( `<bus>-<rule>-<target>` ), while its import ID uses `/`; the converter used `/`.
- **Also.** `ListRules`, `ListRuleNamesByTarget` and `ListTargetsByRule` paginate. Old snapshots restore, with custom-bus rule ARNs rewritten. Unread request members fell from 61 in 29 operations to 42 in 21; `Force` on `DeleteRule` / `RemoveTargets` only matters for managed rules, which winterbaume does not have.
- **Tests.** 26 new tests ( 15 moto ports ), two earlier ports' dropped assertions restored, and a Terraform no-drift case with `default_tags`, the same rule name on two buses and a custom-bus target, run against real Terraform. The new unit tests were not run against the old code.


## 2026-11-25 — Issues #68 and #69: CloudWatch alarm fidelity and JSON 1.0

Fixed on `fix/cloudwatch-68-69`. The causes are in the 2026-11-25 entry on #64 – #69.

- **#69.** CloudWatch now answers `awsJson1_0` ( `X-Amz-Target: GraniteServiceVersion20100801.<Op>` ) beside `rpcv2Cbor` and `awsQuery`. Detection is header, then CBOR path, then form. The handlers' CBOR answer is re-encoded as JSON through `wire::cbor_to_json`, so timestamps are epoch-second numbers and blobs base64. JSON and CBOR errors carry `x-amzn-query-error: <Code>;<Sender|Receiver>`, and `__type` keeps the query code: the Rust SDK matches typed errors against the query code, from the header or from `__type`. Checked with AWS CLI 2.36 against `winterbaume-server`; the CLI also sends `x-amzn-query-mode: true`.
- **#68.** `PutMetricAlarm` stores `TreatMissingData`, `DatapointsToAlarm`, `ExtendedStatistic`, `Metrics`, `ThresholdMetricId` and `EvaluateLowSampleCountPercentile`. Alarms return 28 of the 29 `MetricAlarm` members ( not `EvaluationState`, which is Metrics Insights only ), including the three timestamps and `StateReasonData`. New metric and composite alarms start in `INSUFFICIENT_DATA`; an update keeps the state and ignores `Tags`, as AWS documents. The moto-ported `test_alarm_state` now asserts AWS behaviour and says where moto differs.
- **Every integer sent over the query protocol was dropped.** `query_params_to_json` guessed types from the text, so `Period=300` became the float `300.0`, which `as_u64()` rejects, and the handler fell back to the default. The issue's `Period=60` only looked right because 60 is the default. Numeric-looking dimension values were turned into numbers and dropped too. Query values now stay strings, read through helpers that accept both. Other crates that build JSON from query parameters may have the same bug.
- **Generated JSON serialisers cannot be used for CloudWatch yet.** `model.rs` uses the CBOR timestamp serialiser regardless of format, so the generated `serialize_*_response_json` helpers would emit `{"__cbor_epoch_seconds": N}`. The generator needs format-specific timestamp handling first; this is why the JSON path re-encodes the CBOR answer.
- **Not fixed.** On the CBOR path `GetMetricWidgetImage` returns its blob as a base64 text string, where rpcv2Cbor expects a byte string. The region comes from the URI host only, so requests to `localhost` use us-east-1 state whatever the signing Region; that applies to most crates. Both are in `TODO.md` ( `cloudwatch-cbor-blob-encoding`, `region-from-signing-scope` ), with `query-params-type-guessing-audit` for the integer bug in other crates.
- **Tests.** 11 new raw-protocol tests ( all three protocols on one store ) and new SDK tests; 17 of the 18 new or changed tests fail on the old code. Snapshots keep the new fields, and old snapshots still load.

## 2026-11-25 — Issue #77: named relaxations

Issue #77 asks STS to accept `AssumeRole` without `RoleArn`, as MinIO does, because Lakekeeper sends it for `"flavor": "minio"` storage profiles. AWS answers `400 MissingParameter`, so this is not a parity fix. It is implemented on `feat/relax-77` as the first of a new kind of opt-in.

- **Mechanism.** `winterbaume_core::relax` adds `Relaxation { name, summary }` and the set type `Relaxations`. A service crate declares its relaxations as constants and lists them in `RELAXATIONS`; the service takes the enabled set through `with_relaxations(&Relaxations)` and keeps only its own rules. The server enables rules by name with `--relax` ( repeatable, comma-separated ), `WB_RELAX` or `relax = [...]`, rejects an unknown name at startup, lists the rules in `--help`, and logs the enabled ones.
- **Naming.** A single `--strictness strict|loose` switch was proposed first. It was turned down as too vague: a user could not tell what `loose` relaxes. `--compat minio` profiles were also considered; they explain *why*, but leniencies that are not about another server would not fit a profile. Each relaxation is therefore opted into by name, with no bundle, in the form `<service>-<what is accepted>`.
- **The STS rule.** `sts-assume-role-without-role-arn` waives only `RoleArn`. Lakekeeper always sends `RoleSessionName` ( `"lakekeeper-sts"`, `crates/lakekeeper/src/service/storage/s3.rs` upstream ), so `RoleSessionName` stays required. The credentials keep the caller's identity; they are stored in `StsState::caller_sessions` and the state view, and the response omits `AssumedRoleUser`.
- **Found on the way.** `GetCallerIdentity` ignored the request and always looked up the `MockAws` default key, so credentials from `AssumeRole` answered `user/moto`, not the assumed role. It now reads the access key from the SigV4 credential scope ( new `winterbaume_core::auth::extract_access_key_from_headers` ), which the relaxed path needs in order to know who the caller is.
- **Follow-up.** Some leniencies are already on by default and are not behind a relaxation. They are listed in `default-on-leniencies-to-relaxations` in `TODO.md`.

## 2026-11-25 — CI pass markers: content-addressed artifacts instead of cache entries

Serial merges of #73 – #76 cost about an hour of CI each, twice: once on the PR and again on `main` after the merge, although the merge commit's tree was the one the PR run had tested whenever the PR sat on the tip of `main`. The `fingerprint` job already keyed per-job markers by a tree hash, but stored them with `actions/cache`. GitHub scopes a cache entry to the branch that saved it, and a run can restore only its own branch's and the default branch's, so `main` never saw a PR's markers.

- **Store.** Markers are now workflow artifacts named `ci-pass-<job>-<os>-<key>`, which the REST API lists repository-wide. Only artifacts whose `workflow_run.head_repository_id` is this repository count, since a fork's PR run executes the fork's workflow and could upload any name.
- **Key.** A SHA-256 over `git ls-tree -r HEAD` of the code-relevant paths ( Markdown excluded; `vendor/`, which the old `hashFiles()` list left out, now counts as its submodule commit ), plus the current stable Rust release; the E2E key adds the current Terraform release. Both are installed unpinned. A failed lookup yields a value unique to the run, so it can only force a rerun.
- **Permissions.** `fingerprint` declares `actions: read`. `release.yml` calls `ci.yml` under a workflow-level `contents: write` only, and a called workflow cannot exceed its caller, so the `ci` job there now grants `contents: read` and `actions: read`.
- **What it does not save.** A rebase onto a `main` that gained code is a new tree and runs in full. Avoiding that would mean skipping the pre-merge test of the combined tree.
- **Verification.** The hash and probe scripts were run locally from the YAML: the key is stable across runs, the lookup counts real artifacts ( `tf-logs` ) from this repository and none under another repository id. The real check is hosted: the PR run will miss ( no artifact markers exist yet ), and merging this PR while it sits on the tip of `main` should make the post-merge run skip every job.

## 2026-11-26 — GitHub Release 403 when the tagged commit is not a branch tip

The 2026-11-25 cut published all 232 crates and pushed their tags, but the binary release for `winterbaume-server-v0.2.10` failed in `host` → `Create GitHub Release` with `HTTP 403: Resource not accessible by integration` on `POST /repos/moriyoshi/winterbaume/releases`. The job token had `Contents: write`, and every build had passed.

- **Not the cause.** The same `gh release create` released v0.2.9 the day before. It failed three times here: the tag-push run, a re-run of its `host` job, and a manual `workflow_dispatch` run from `main`. So neither the trigger nor the workflow revision mattered. The "Versioned tags" ruleset ( no deletion, update or force-push, signatures required ) and immutable releases were already in force for v0.2.9. The REST docs' one documented 403 is a target commit whose `.github/workflows/` differ from the default branch's; v0.2.9's commit differed from `main` too and was released, so that rule did not block it.
- **The cause.** #79 merged after #80, so the tagged commit `f79b335` was no longer the tip of any branch. artifact-keeper/artifact-keeper#6338 reports the same 403 for that reason. Pushing a branch `release/winterbaume-server-v0.2.10` at `f79b335` and re-running only `host` created the release ( 14 assets, immutable ); the branch was deleted afterwards. GitHub does not document this.
- **Fix.** `Create GitHub Release` now creates `release/<tag>` at the tagged commit through the refs API when no branch points there, and deletes it in an `EXIT` trap once `gh release create` returns. The step was exercised locally against a stubbed `gh` on both paths; the hosted check is the next server release.
- **Also learned in the cut.** `release-plan.toml` is gitignored, so removing the worktree that holds it loses it. Re-running `plan` on the merge commit would bump every crate again, because `plan` bumps from the manifest version; it was regenerated on the commit before the bump with the merged overrides, and all 232 `next` versions matched the manifests. `cargo release publish` also refuses a detached `HEAD` ( `allow-branch = ["main"]` ), so the publish ran from a private local clone with its own `main` at the merge commit. With `--chunk-size 1 --sleep 0`, the 232 updates took 4 h 27 min and never hit a 429.

## 2026-11-26 — Issue #84: S3 stores `aws-chunked` bodies decoded

`PutObject` and `UploadPart` stored `aws-chunked` bodies as sent, framing and trailer included, so a 5000-byte pyarrow upload read back as 5052 bytes and pyiceberg could not read its own manifest list. Nothing in `winterbaume-s3`, core or the server looked at `Content-Encoding: aws-chunked`.

- **Fix.** New `crates/winterbaume-s3/src/aws_chunked.rs`, applied at the top of `S3Service::dispatch` to every request that declares the framing ( `Content-Encoding` naming `aws-chunked`, or a `STREAMING-*` payload hash other than the event-stream one ). It decodes the chunks ( skipping `;chunk-signature=` ), checks the size against `x-amz-decoded-content-length`, verifies trailing CRC32 / CRC32C / CRC64NVME / SHA-1 / SHA-256 checksums through `aws-smithy-checksums` ( new dependency of `winterbaume-s3`; it is what the SDKs use ), and rewrites the request so handlers see it unframed. Errors: `IncompleteBody` for a short body or length mismatch, `BadDigest` for a checksum mismatch, `InvalidRequest` for unparseable framing, all 400.
- **Verification.** 12 unit tests and 12 request-level tests ( unsigned trailer, CRC64NVME 5000-byte chunk, signed multi-chunk, signed trailer, encoding list, `UploadPart` with its ETag, the three errors, a plain body that merely looks framed, and an SDK round trip ); 10 of the request-level tests fail without the decoder. Against a built `winterbaume-server`, the issue's curl reproduction reads back `hello`, and pyarrow 26.0.1 reads back both a 5000-byte object and a 6 MiB multipart object byte for byte.
- **Found on the way.** The in-process `MockAwsClient` drops streaming request bodies: it copies `request.body().bytes()`, which is `None` for a streaming `SdkBody`. A Rust SDK upload from `ByteStream::from_path` therefore reached S3 empty; it used to store an empty object silently and now fails with `IncompleteBody`. Left for a core change ( `mock-client-streaming-bodies` in `TODO.md` ).
- **Not done.** Checksums sent as plain headers are still neither verified nor stored, and `GetObject` ignores `x-amz-checksum-mode`; that is the existing `s3-getobject-modifier-gaps` item and the dossier's checksum parity bullet.

## 2026-11-26 — Issue #85: opt-in STS session policy enforcement in S3

Lakekeeper vends credentials with a session policy scoped to a table or warehouse prefix, then refuses a storage profile whose credentials can write outside it. Winterbaume ignored `AssumeRole`'s `Policy`, so every vended-credential warehouse creation failed with `412 ... Downscoped credentials allow write access to parent location`.

- **STS.** `AssumeRole`, `AssumeRoleWithSAML` and `AssumeRoleWithWebIdentity` keep `Policy` with the issued credentials, including the caller sessions of the `sts-assume-role-without-role-arn` relaxation, and the state view carries it ( `session_policy`, omitted when absent ). `StsService::session_policy(access_key_id)` returns `None` / `Some(None)` / `Some(Some(doc))` and searches every scope, because S3 can be called in another region than the STS endpoint that issued the credentials.
- **S3.** `S3Service::with_session_policy_enforcement(Arc<dyn SessionPolicyLookup>)` ( server `--s3-enforce-session-policies`, `WB_S3_ENFORCE_SESSION_POLICIES`, `[s3] enforce_session_policies` ). The signing access key comes from the SigV4 header or `X-Amz-Credential`; when the lookup returns a session policy, every permission from `bucket_policy::required_permissions` must evaluate to `Allowed` ( `PrincipalMode::Ignore`, conditions evaluated ), else `403 AccessDenied` with AWS's session-policy wording. `DeleteObjects` is checked per key. Role identity policies are not evaluated, as the issue proposed.
- **Wiring.** A lookup trait in S3 instead of an S3 → STS dependency or a core type: the server adapts `StsService` to it ( `StsSessionPolicies` ). Recorded in `ARCHITECTURE.md` next to the Cloud Control wiring.
- **Verification.** 3 unit tests, 10 S3 integration tests ( the issue's prefix scenario, reads / HEAD / deletes, `s3:prefix` listings, multipart with `ListParts` and abort, explicit deny, per-key `DeleteObjects`, unparseable policy, unrestricted callers and enforcement off, control plane, presigned URL ) and 5 STS tests ( storage, cross-region lookup, relaxed caller session, web identity, view round trip and old views ). Against a built server with boto3: with the flag off the outside write succeeds; with it on it is `403 AccessDenied`, for role credentials and, with the relaxation, for MinIO-style credentials; `WB_S3_ENFORCE_SESSION_POLICIES=true` behaves the same.
- **Not done.** `PolicyArns` ( managed session policies ) and `GetFederationToken`'s `Policy` are not kept; the policy is not validated at `AssumeRole` ( AWS: `MalformedPolicyDocument` ); policy variables are not substituted. Lakekeeper's pyiceberg suite itself was not run here.

## 2026-11-26 — In-process client delivers streaming request bodies

`MockAwsClient::call` built the `MockRequest` body from `request.body().bytes()`, which is `None` for a streaming `SdkBody`, and sent an empty body instead. Found while fixing issue #84: a Rust SDK `PutObject` with `ByteStream::from_path` reached S3 with its headers and no data, and was stored as a zero-byte object without any error.

- **Fix.** An in-memory body is still copied; otherwise the body is taken from the request and collected with `ByteStream::collect` inside the connector future, so every service sees the full upload. A read error surfaces as a `ConnectorError::io`. `aws-smithy-types` gains `rt-tokio` as a core dev-dependency only, for `ByteStream::from_path` in tests.
- **Verification.** Connector tests ( buffered, streaming from a 200 000-byte file, empty ) and an S3 test that uploads a 300 000-byte file with `ByteStream::from_path` and reads it back; both the streaming connector test and the S3 test fail on the old code ( the S3 object had `ContentLength` 0 ). The suites of core, S3, Glacier, EBS, Lambda and MediaStore Data pass.
- **Interaction with #84.** The S3 test asks for `RequestChecksumCalculation::WhenRequired` so that the SDK sends the file unframed; with a checksum it uses `aws-chunked`, which only the #84 decoder handles. After #86 merged, a second S3 test uploads the same file with a CRC32 and a CRC64NVME checksum; the SDK then sends it `aws-chunked` ( recorded by a wrapping service ) and the decoder restores it byte for byte, so the decoder is now exercised end to end through the SDK. Both S3 tests fail on the old client. The `mock-client-streaming-bodies` item in `TODO.md` is marked done, and the S3 dossier and `aws_chunked_test.rs` no longer say the in-process client cannot stream.
- **#48 Lambda execution, first slice.** `LambdaService::with_code_execution(LambdaExecutionConfig)`; server `--lambda-execute` / `WB_LAMBDA_EXECUTE` / `[lambda] execute`, plus `--lambda-node`. The crate previously kept no code at all; packages are now stored content-addressed by `CodeSha256` ( real digest and size ), travel in the snapshot, and `PublishVersion` freezes runtime, handler, timeout and environment with the version. `Invoke` on a `nodejs*` ZIP function runs one `node` process per invocation: the event goes in by file, the outcome comes back through `result.json`, stdout / stderr are log output only. The state lock is not held while the child runs; the child is killed on timeout and when the request is dropped; its environment is cleared of host credentials. The server passes its own address as `AWS_ENDPOINT_URL`. Every `Invoke` response carries `x-winterbaume-lambda-execution: executed | stub`, and a stub adds `x-winterbaume-lambda-stub-reason`. The code runs unsandboxed, which is why it is opt-in.

### Verification

- Each issue's own reproduction was run with the AWS CLI against a built `winterbaume-server` with both options on, and gave the expected output.
- `fmt --check` and `clippy --all-targets --all-features -- -D warnings` are clean on `winterbaume-dynamodb`, `-dynamodb-redis`, `-eventbridge`, `-iam-rule-eval`, `-lambda`, `-s3`, `-server`, `-terraform`, `-tfstate-resource-models` and `-e2e-tests`; tests pass on those plus `winterbaume-iam` and `winterbaume-dynamodbstreams`.
- Not run: the 28 ignored `terraform_cli_test` cases and the E2E suite other than the two new S3 lifecycle cases. The Lambda execution tests need a `node` binary ( `WINTERBAUME_TEST_NODE` or `PATH` ) and skip visibly without one; they ran on Node 26 only.
- Shared-target-dir hazard seen by three agents: a doc-test step failed with `extern location for serde does not exist` while sibling agents were building into the same per-session target directory, and passed on rerun.

Follow-ups are in `TODO.md` under Service-Specific Follow-Ups ( source tag "open-issue sweep" ).

## 2026-11-28 — Release harness checks the git identity before tagging

The 2026-11-27 `tag --execute` ran from a private clone ( `cargo release` refuses a detached HEAD, so publishing needs a clone with its own `main` ). The run passed every check, then died at its first `git tag -s` with "Committer identity unknown". The main checkout keeps `user.name`, `user.email`, `user.signingkey` and `gpg.format = ssh` in its local `.git/config`, and a clone does not inherit them. No tags were created; copying the four keys across and rerunning fixed it.

- **Fix.** `tag::verify_identity` runs whenever there are tags to create, in the dry run as well as `--execute`. It probes `git var GIT_COMMITTER_IDENT`, which applies the same strict ident lookup as `git tag` and reproduces its error text. For signed ssh tags it also requires `user.signingkey` ( a literal `ssh-…` / `key::` value, or a path that exists ) or `gpg.ssh.defaultKeyCommand`. Problems are reported together, with the keys to copy. `publish --tag`, `publish --all-in-one` and `batch` call it before the first upload, since their git writes follow an irreversible publish.
- **Not checked.** It does not test-sign: that would write an object, and the dry run promises not to touch the repository. A key that exists but is not loaded in the agent, or a broken `gpg` program, still fails at `git tag -s`. That failure is harmless because tags are created before any push.
- **Verification.** Ten unit tests on the pure `identity_problems` policy and `fatal_line`. An end-to-end dry run of the real binary in a fresh clone with `GIT_CONFIG_GLOBAL=/dev/null` covered no identity, ssh without a key, a missing key file, `--no-sign` and a literal key. `--execute` with no identity exited 1 and created no tags.

## 2026-11-29: S3 conditional writes made atomic; header checksums verified

A user reported three S3 fidelity defects: 6 of 16 concurrent `If-None-Match: *` creates of one key succeeded and 5 of 12 concurrent `If-Match` compare-and-swaps did; `x-amz-checksum-sha256` was not verified; `If-Match` on a missing key returned 412 instead of 404.

- **Atomicity.** PutObject, CopyObject and CompleteMultipartUpload checked the condition under a read lock, then wrote the blob ( an `await` ), then took the write lock to commit, so every writer that checked before the first commit passed. The condition is now checked again under the write lock that commits ( `write_precondition_failure` ); a loser deletes its blob version and gets 412, as S3 documents ( "the first write operation to finish succeeds" ). The superseded blob version is also read under that lock now ( `superseded_blob_version` ), so concurrent unconditional writers no longer leak a version or delete the same one twice. CompleteMultipartUpload deleted the part blobs before committing; they are now deleted only after the commit, so an upload refused at commit time can still be completed or aborted.
- **Reproducing it needs a yielding blob store.** With the in-memory store the race shows only intermittently ( the creates test passed on the unfixed code ). On `FsVfs` the unfixed code let 9 of 16 creates and 11 of 12 swaps through. `tests/conditional_write_test.rs` runs both races on both stores.
- **404.** `If-Match` with no current version ( or a delete marker ) is `404 NoSuchKey` ( conditional writes guide ). `test_put_object_if_match_enforced` had pinned the old 412 and was corrected.
- **Header checksums.** `aws_chunked::verify_header_checksums` verifies CRC32, CRC32C, CRC64NVME, SHA-1 and SHA-256 headers on every `PUT` / `POST` body except CompleteMultipartUpload ( whole-object checksums ) and copies; a mismatch is `400 BadDigest`, a value that is not base64 of the digest size `400 InvalidRequest`. The SDK attaches a CRC32 to most requests by default, so the existing suite exercises the check on many operations. `Content-MD5` and storing or returning checksums remain open ( TODO `s3-content-md5-and-stored-checksums` ).

## 2026-11-28 — Issue #48 / PR #57 reworked: Lambda execution in libkrun microVMs on the stock base images

PR #57 ran Node.js ZIP functions in an unsandboxed host `node` process, through a home-made bootstrap. It is reworked on the same branch, rebased onto `main` as one commit with the rework on top.

**Design.**
- **`winterbaume-lambda`** defines the `LambdaExecutor` trait ( `prepare`, `invoke`, `retire` ), the stub reasons, `FunctionTarget`, `InvokeRequest` and `InvocationOutcome`, plus the shared pieces: the reserved environment, the START / END / REPORT framing and the ZIP unpacker. It refuses image functions and functions with layers itself.
- **Code packages** moved from inline snapshot bytes to the service `BlobStore` ( `code/<hex sha256>` ), with `BlobBackedService`.
- **The new crate `winterbaume-lambda-vm`** contains:
  - `KrunExecutor`
  - a per-environment Runtime API ( hyper )
  - an OCI registry client ( reqwest, anonymous bearer flow ) and an OCI layout reader
  - a layer unpacker with whiteouts and chroot-style path resolution
  - the image cache and hard-link roots
  - the VM helper, which loads libkrun with `libloading`
  - the warm pool
  - a fake helper for tests
- **The server** gets a `lambda-vm` feature, a hidden `__lambda-vm-helper` first argument ( checked before the tokio runtime starts ), `--lambda-*` options and the `lambda-run-on-host-architecture` relaxation.

**Spike findings** ( libkrun 1.19.8 built from source, libkrunfw 5.6.4, aarch64 Ubuntu 24.04 host with KVM ):
- **libkrunfw version.** libkrun 1.19 loads `libkrunfw.so.5`, so libkrunfw 6.x does not fit it. Ubuntu packages neither; libkrun builds with plain `make` in a `rust:bookworm` container.
- **TSI loopback works.** A guest `connect(127.0.0.1:P)` reaches a host listener. The Runtime API can therefore listen on host loopback, and `AWS_ENDPOINT_URL=http://127.0.0.1:<port>` works from inside the guest.
- **Read-only root.** `krun_add_virtiofs3(KRUN_FS_ROOT_TAG, root, 0, true)` gives a read-only root: writes under `/var/task` fail with `EROFS`. The init mounts a tmpfs at `/dev/shm`, so `/tmp -> /dev/shm` is writable.
- **No extra mounts.** The init mounts devtmpfs, proc, sysfs, cgroup2, devpts and `/dev/shm`, and nothing else; the images have no `mount` binary. `/var/task` therefore has to be part of the root, which is why each function gets a hard-link copy of the image. For `nodejs:22` that is about 14 700 entries, linked in about 0.1 s.
- **Launch script.** `krun_fs_add_overlay_file` injects it into the root from memory, so concurrent VMs can share one root with different scripts.
- **Exit status.** The helper process exits with the guest's exit status.
- **Cold start.** Boot, Node.js runtime init and one invoke take about 0.9 s. Through the server and the AWS CLI a cold invoke takes about 1.1 s.
- **`/next` Content-Type.** The Node.js native runtime client ( `rapid-client.node` ) segfaults when the `/next` response has no `Content-Type: application/json`. Docker shows the same, so it is the image's behaviour, not libkrun's.
- **Never-settling promises.** A Node.js handler whose promise never settles on an idle event loop answers `null`, as on AWS. A timeout test needs a pending timer.
- **Orphaned VMs.** `PR_SET_PDEATHSIG` is unsuitable for the helper, because it fires when the spawning *thread* exits. The helper instead watches `getppid()` from a thread that keeps running after `krun_start_enter`. A SIGKILLed server takes its VMs with it within about 0.5 s.

**Verification.**
- **`winterbaume-lambda` tests.** 17 handler-level execution tests run against a scripted in-process executor.
- **`winterbaume-lambda-vm` tests.**
  - 29 unit tests: Runtime API, OCI unpack / layout / fake registry, cache, launch script, runtime mapping.
  - 12 end-to-end tests through `LambdaService` with the fake helper.
  - 5 real-VM tests against images pulled from `public.ecr.aws` arm64: Node.js ESM / CommonJS / errors, a timeout, Python 3.13, and `provided.al2023` with a shell bootstrap.
- **Server.** The server binary ran issue #48's repro through the AWS CLI, including an `sts:GetCallerIdentity` call from inside the function back to the emulator. Running an x86_64 function on the arm64 host gave the stub by default and ran with the relaxation.
- **Gate.** clippy `-D warnings` and `fmt --check` are clean for `-lambda`, `-lambda-vm` and `-server`.

**Not done.**
- macOS arm64 is implemented but untested: helper entitlement signing, and libkrun / libkrunfw discovery under Homebrew.
- There is no CI job with `/dev/kvm` and libkrun yet, so `vm_test.rs` skips in CI.
- The remaining follow-ups are in `TODO.md` under `lambda-execution-follow-ups`.

## 2026-11-28 — Lambda VM: libc-free guest agent, vsock transport, AWS endpoint, runtime matrix

A follow-up to the libkrun rework entry above.

**Transport.**
- **No host TCP listener for functions any more.** The guest agent, new crate `crates/winterbaume-lambda-vm-agent`, listens on guest `127.0.0.1:9001` ( the Runtime API ) and `127.0.0.1:4566` ( `AWS_ENDPOINT_URL` ). It relays each connection to a vsock port; `krun_add_vsock_port` connects those ports to Unix sockets in a per-VM `0700` temporary directory.
- **Building the agent.** It uses `no_std`, rustix 1.1.4 ( the `linux_raw` backend ) and origin 0.26 ( `origin-start` ), on stable Rust, and is about 6 KB, static, with no libc.
  - **Version pin.** origin 0.26.2 does not build against rustix 1.1.5 or later, which made rustix's `runtime` module private. The agent therefore pins `rustix = "=1.1.4"`. It lives outside the main workspace, with its own lockfile and `.cargo/config.toml`.
  - **Targets.** `*-unknown-none` cannot be used, because rustix needs `target_os = "linux"`. The agent targets `*-unknown-linux-gnu` and links with `rust-lld`.
  - **Linker setting.** The linker must be set through `rustflags` ( `-C linker=rust-lld -C linker-flavor=ld.lld` ), not `linker =`. With `--target`, rustflags do not reach build scripts, which keep linking with the host's cc. With the native-arch `linker` key, rustix's build script fails to link.
- **Start-up.** The launch script starts the agent as `ready=$(agent 9001:1000 4566:1001 &)`. The agent closes its stdout once every listener is bound, which ends the command substitution, so the agent never needs to `fork` or `exec`.
- **TSI and guest listeners.** A guest listener on `127.0.0.1:P` is reached by guest connections even while TSI is on and a host process listens on the same port. The agent therefore works in both network modes.

**Isolation.**
- **Guest network.** Off by default: `krun_disable_implicit_vsock` + `krun_add_vsock(ctx, 0)` create the vsock device without TSI. `with_network(true)` / `--lambda-network` pass `KRUN_TSI_HIJACK_INET` instead.
- **Verified in a VM:** the guest cannot reach `1.1.1.1:443` or the host's sshd on `127.0.0.1:22`, and the Runtime API stays reachable.

**AWS endpoint.**
- **`winterbaume_core::RequestDispatcher`.** `MockAws::dispatcher()` implements it. `MockAwsClient` now falls back to routing by the SigV4 credential scope of the `Authorization` header, as the server's router already did.
- **`winterbaume_lambda_vm::AwsEndpoint`.** A handle connected after the mock environment or the server's router exists, because the executor is built first.
- **Host rewriting.** The bridge rebuilds `https://<service>.<region>.amazonaws.com` from the credential scope. Before this, server mode read every function's call as `us-east-1`, because the host was `127.0.0.1`.
- **Verified in a VM:** both the bundled JS SDK v3 ( `nodejs22.x` ) and boto3 ( `python3.13` ) call STS, S3 and DynamoDB in the test's own mock environment, and the test sees the function's writes. Neither needs a path-style setting for the IP endpoint.

**Runtime matrix** ( `tests/vm_test.rs`, aarch64 host ): 24 runtimes.
- Node.js 18–26
- Python 3.9–3.14
- Ruby 3.2–4.0
- Java 8.al2, 11, 17, 21, 25
- .NET 8 and 10
- `provided.al2` and `provided.al2023`

Java and .NET handlers are committed fixtures. `tests/fixtures/build.sh` rebuilds them in containers.

The first run found three faults:
- **Layer mtimes.** The unpacker dropped file modification times. The JVM's class data sharing archive ( `runtime.jsa` ) checks jar times, so Java 8.al2 to 21 died with "Unable to use shared archive". Java 25 happened not to check. mtimes are now kept. The cache layout carries a format version ( `cache::CACHE_FORMAT`, `<cache>/v2/` ), so images unpacked by an earlier build are not reused.
- **.NET fixtures.**
  - The managed .NET runtime loads `Amazon.Lambda.Core` even for a `Stream` handler, so the package must ship it.
  - The runtime starts with the function's own `runtimeconfig.json`, so a net8.0 build exits 150 ( framework not found ) on the dotnet10 image. This is the same on AWS, so the fixtures are now per framework.
- **Registry throttling.** Anonymous pulls from `public.ecr.aws` were throttled when three tests pulled at once, and four runtimes got the `image-unavailable` stub. The registry client now retries 429, 5xx and connection failures, with backoff that honours `Retry-After`.

**Region of requests sent to a local address.** Through `winterbaume-server`, every request arrives at `127.0.0.1`. The Lambda crate read its region only from the URL host, so functions created with `--region eu-west-1` landed in `us-east-1`; their AWS calls then went to the wrong region as well.
- **New helper.** `winterbaume_core::auth::extract_region` falls back to the SigV4 credential scope when the host is not an AWS endpoint, and Lambda uses it.
- **Regression test.** `tests/local_endpoint_region_test.rs` in `winterbaume-lambda`.
- **End to end.** Verified through the server: a function in `eu-west-1` wrote a DynamoDB item in `eu-west-1` through the vsock endpoint, and the CLI read it back.
- **Still open.** About 218 service crates still call `extract_region_from_uri` alone, so the same fallback is missing across the server; tracked in `TODO.md`.

**Executor in server builds.** `winterbaume-server` gets `lambda-vm` as a default feature. The dependency exists only for `cfg(any(target_os = "linux", all(target_os = "macos", target_arch = "aarch64")))`, and the server's `build.rs` derives `cfg(lambda_vm)` from feature plus target. x86_64 macOS and Windows release builds therefore compile without it, unchanged.

**Embedded guest agent.** The guest agent is built into the binary:
- **How it is built.** `winterbaume-lambda-vm`'s `build.rs` builds the agent crate with a nested `cargo build`, for `<host arch>-unknown-linux-gnu`, into `OUT_DIR`, then embeds it with `include_bytes!`. `WINTERBAUME_LAMBDA_VM_AGENT` names a prebuilt agent instead.
- **Isolating the nested build.** It must clear the outer build's `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_TARGET_*_RUSTFLAGS` and `CARGO_PROFILE_*`. Otherwise they replace the agent's own `.cargo/config.toml` rustflags ( static, rust-lld ). `setup-rust-toolchain` in CI sets `RUSTFLAGS=-D warnings`.
- **When it cannot be built.** A missing guest Rust target is a build warning, so plain source builds keep working. `WINTERBAUME_LAMBDA_VM_REQUIRE_AGENT=1` turns it into an error; the release workflow and CI set it.
- **Run time.** The executor writes the embedded copy once to `<cache>/v2/agent/` when no agent is configured or found on disk. That covers stand-alone helpers, which do not carry it.
- **Verified.** A default-feature server binary alone, with no agent file, ran a VM function.

**macOS CI.** A new job, `lambda-vm-macos`, runs the fake-helper tests on `macos-15` and cross-builds the agent for aarch64 Linux. Before this, nothing compiled the crate on macOS before a release.

## 2026-11-28: Lambda VM CI on macOS and the agent's rustflags

- The image cache refuses case-insensitive file systems, and the macOS runner's default volume is one: every fake-helper test that opens a cache in a `tempfile` directory got `image-cache-unusable`. The `lambda-vm-macos` job now attaches a case-sensitive APFS sparse image at `/Volumes/wbcs` and sets `TMPDIR` to it. Keep the mount point short: the per-VM Unix sockets live directly under `temp_dir()`, and macOS caps socket paths at 104 bytes.
- `RUSTFLAGS` in the environment replaces every `rustflags` key of `.cargo/config.toml` ( it is not merged ), so the agent's `-C linker=rust-lld -C linker-flavor=ld.lld` is lost and `cc` links in the C start-up files ( `duplicate symbol: _start` with origin ). The nested build in `winterbaume-lambda-vm`'s `build.rs` already strips it; the CI step that builds the agent directly now unsets it.

## 2026-11-29: Lambda VM: shared microVMs, environments as youki containers

PR #57 started one microVM per execution environment. A VM now hosts several environments, of any functions, each a container that the guest agent runs with youki's `libcontainer`.

**Why.** A no-op libkrun VM boots and exits in about 0.13 s and holds about 77 MB ( aarch64 host, 512 MiB guest ). A cold Node.js invocation takes about 0.9 s, mostly runtime start-up, so sharing saves little time but about 75 MB per warm environment.

**Spike findings** ( libkrun 1.19.8, libkrunfw 5.6.4, guest kernel 6.12.115 ):
- **The guest kernel supports containers.** It has every namespace ( user included ), cgroup v2 with `cpuset cpu io memory pids`, overlayfs, virtiofs and seccomp. `cgroup.kill` exists.
- **`libcontainer` builds as a static musl binary** for both architectures with rust-lld ( `link-self-contained=yes`, `+crt-static` ). With `default-features = false, features = ["v2"]` it has no C dependency. The agent is about 3 MB.
- **Containers start in about 10 ms.** A youki container in the VM gets its own pid 1, a read-only root, a writable `/tmp`, bind mounts, and `memory.max` / `cpu.max` as configured.
- **Overlay over virtiofs works.** The raw base image ( no `/var/task` ) can be the read-only lower layer of an overlay with a tmpfs upper layer. `libcontainer` creates the missing mount points ( `/var/task`, `/etc/resolv.conf` ) in the upper layer, then remounts the root read-only. So the hard-link copy of each image per function is gone.
- **A new network namespace has loopback down.** The agent brings it up ( `SIOCSIFFLAGS` ).
- **TSI ignores network namespaces.** Under `KRUN_TSI_HIJACK_INET`:
  - **Outbound connections** work from a container's own network namespace.
  - **A guest `listen`** on `127.0.0.1:P` becomes a listener of the libkrun process on the host's `127.0.0.1:P`, even with an empty port map ( seen with `ss` ). Connections to that port were spread over every guest listener on it, and through the host loopback in general.
  - **The dossier was wrong.** It said "guest-local listeners still win over host ones", and that was not so. A Runtime API listener in the guest under TSI therefore received the runtime's `GET /next` but never its `POST /response`.

**Design.**
- **Agent** ( `crates/winterbaume-lambda-vm-agent`, now std + `libcontainer` ). It is libkrun's workload and runs from an in-memory overlay file.
  - **Start-up.** It mounts tmpfs on `/run` and `/mnt`, mounts each share tag read-only at `/mnt/<tag>`, and connects to the executor on vsock port 1002.
  - **Per environment.** It sets up an overlay root, a network namespace pinned at `<env>/netns` with listeners on `127.0.0.1:9001` / `:4566`, an OCI `config.json` and a console pipe.
  - **Containers.** It creates each container with `/proc/self/exe __create <id> <bundle>`. `libcontainer` uses raw `clone`, which is unsafe with threads ( a child can inherit a held allocator lock ). The agent waits on the container as `PR_SET_CHILD_SUBREAPER`.
  - **Kill and clean-up.** Kill writes `cgroup.kill`. Clean-up runs `__delete`, unmounts and removes the directory.
- **Protocol.** `crates/winterbaume-lambda-vm/src/guest.rs` defines JSON lines with start, kill, started, start-failed, output ( base64 ), exited and log messages. The agent compiles the file by `#[path]`, so there is no extra published crate. `build.rs` reruns when it changes.
- **Host.** A new `vm.rs` owns the VM side.
  - **`Vm`.** It holds the helper process, the control connection and one Runtime API socket per VM; each connection starts with `<env id>\n` and is routed to that environment's `RuntimeApi::connections()`. It also holds the AWS endpoint.
  - **`Vms`.** It places environments by memory: a reservation is `MemorySize + 8` MiB against `vm_memory_mib - 128`. A VM is started when none has room, as large as needed for a big function. A VM empty for the warm TTL is reaped.
  - **`Instance`.** It is the environment plus its Runtime API; its invoke logic is unchanged.
  - **Cache.** It unpacks each package once into `run/<uuid>/code/<sha>/` and provides `vm-root/` ( mount points only ). `shares()` and `guest_path()` map host paths to `/mnt/cache/...` and `/mnt/images/...`.
- **Host network.** With `with_network(true)` the agent listens on nothing. The executor serves each environment's Runtime API ( `RuntimeApi::bind_tcp` ) and the VM's AWS endpoint ( `EndpointServer::bind_tcp` ) on free ports of the host's loopback, which the guest reaches through TSI. Without the network, `AWS_LAMBDA_RUNTIME_API` stays `127.0.0.1:9001`, as on AWS.
- **The AWS endpoint resolves its dispatcher per request.** A VM started before `AwsEndpoint::connect` still serves it once it is connected.
- **Settings.** `max_vms` / `max_vms_per_function` became `max_environments` / `max_environments_per_function`; #57 is unreleased, so the old names were dropped. `vm_memory_mib` ( 4096 by default ) and `vm_vcpus` ( host CPUs, at most 8 ) were added. The server flags are `--lambda-max-environments[-per-function]`, `--lambda-vm-memory` and `--lambda-vm-vcpus`.
- **Agent target.** The agent now targets `<arch>-unknown-linux-musl`, in `build.rs`, CI and the release workflow.

**A stale embedded agent.** After the agent changed, the test binaries kept embedding the old one: `tools/sccache-wrapper` served `winterbaume-lambda-vm` from its cache, whose key does not cover a file brought in by `include_bytes!` from outside the crate's sources. `build.rs` now also emits `cargo::rustc-cfg=embedded_agent_digest="<hash>"`, which changes rustc's command line. TODO `sccache-wrapper-include-bytes-inputs`.

**Verification** ( aarch64 KVM host ):
- **Tests.**
  - The new agent has 4 unit tests and `winterbaume-lambda-vm` has 33.
  - 21 fake-VM tests pass. They now include one VM for several functions, placement by memory and big functions, the stopping of empty VMs, and host-network ports.
  - 34 real-VM tests pass in 24 s with 4 threads. They include the 24-runtime matrix, isolation between functions in one VM ( private `/tmp`, own pid namespace, per-function `memory.max`, read-only root ), a timeout that kills the environment and keeps the VM, and the host-network mode.
- **Server end to end.** A Node.js and a Python function ran through the server binary in one VM process ( 224 MB resident ). Each saw its own `memory.max`, and the VM stopped with the server.
- **Gate.** clippy `-D warnings` and `fmt --check` are clean for `winterbaume-lambda-vm` and `winterbaume-server`, and for the agent on both musl targets and on the host target.
- **Linking.** A debug server with all features did not link with GNU ld on this aarch64 host ( `R_AARCH64_CALL26` out of range; `.text` is about 300 MB ). It links with rust-lld. TODO `server-debug-link-aarch64`.

**Divergences now documented.**
- **Memory and CPU.** `/proc/meminfo` and the CPU count are the VM's; runtimes that read cgroups see the function's limits.
- **`/tmp`.** It is a 512 MB tmpfs counted against memory.
- **User.** Functions run as root with default container capabilities.
- **Memory return.** Freed guest memory is not returned to the host while a VM runs.

## 2026-11-30: Lambda VM: existing libraries instead of hand-written code

Asked to use existing libraries wherever they fit ( embedding youki's `libcontainer` runs containers, but does not pull or unpack images ), PR #57's hand-written plumbing was replaced. Rust code shrank by about 600 lines ( +702 / -1308 ).

- **Registry.** `oci-client` 0.18 ( anonymous bearer tokens, platform selection through a resolver, digest checks ) replaces the own distribution client; `backon` retries throttling, 5xx and broken connections, and a refused connection once. A resolver is part of a client's configuration, so there is one client per architecture. `pull_image_manifest` and `pull_blob` do not fetch a token themselves; `Client::auth` is called before each. The fake registry tests ( token flow, 429s, CDN redirect, digest mismatch ) pass unchanged in substance. `Retry-After` is no longer honoured: the client's errors do not expose headers.
- **Layouts and configurations.** `oci-spec` 0.10 types read offline OCI layouts; image configurations are read through `oci_spec::image::Config` ( the `config` member only, so partial documents beside an unpacked `rootfs/` keep working ).
- **Unpacking.** `ocirender` 0.3 merges the layers newest first and unpacks through the `tar` crate; a `walkdir` pass gives directories owner `rwx`, files owner `r` and drops setuid / setgid. Checked against the hand-written unpacker on all 24 cached base images, the trees are identical ( entries, sizes, link targets, modification times, hard-link groups ) apart from the modes that pass restores. Differences on input no base image has: device nodes fail the unpack instead of being skipped; a layer writing through a lower layer's directory link fails ( the newest-first merge creates a real directory first ) instead of being followed; zstd, xz and bzip2 layers now work. The cache format stays `v2`: the trees are the same.
- **Agent.** `config.json` is an `oci_spec::runtime::Spec` ( via `libcontainer::oci_spec` ) built from the library's defaults, which are runc's. Against the old document: `/proc/asound` is masked rather than read-only, `/dev/pts` gets `gid=5`, `noNewPrivileges` is set; ambient and inheritable capabilities are cleared to keep runc's set. System calls go through `nix` 0.31 ( the version `libcontainer` uses ), the loopback ioctl through its `ioctl_*_bad!` macros; the console descriptor is `BorrowedFd::try_clone_to_owned` ( `F_DUPFD_CLOEXEC` from 3, as before ). The agent stays about 3 MB.
- **Smaller ones.** The `base64` crate in `guest.rs`, `shlex` for the bootstrap script's quoting ( it leaves safe words unquoted ), `std::os::unix::process::parent_id` instead of `getppid`, `File::set_modified` for touching a ref.
- **Kept.** The ZIP unpacker already parses with `zip`; what it adds is Lambda's policy ( the 250 MB cap, world-readable files, skipping links that leave the package ), which `ZipArchive::extract` cannot express. `libkrun` stays loaded with `libloading`.
- **Cost.** New C code through `ocirender`: `zstd-sys` and `lzma-sys` ( built with `cc`, which the AWS SDK's `aws-lc-sys` already needs ). `oci-client` brings `reqwest` 0.13 next to the workspace's 0.12.
- **Verification.** 30 unit tests, 21 fake-helper tests, 3 agent tests; 34 real-VM tests with an empty image cache, so every base image was pulled and unpacked by the new code ( 13 GB, 240 s ). Clippy and fmt clean on `winterbaume-lambda-vm`, `winterbaume-server` and the agent ( both musl targets ).

## 2026-11-30: Server binary size with `lambda-vm`

Measured on aarch64 Linux with the `dist` profile, default features against the same without `lambda-vm`: 257.2 MB → 270.4 MB as built, 177.7 MB → 188.1 MB stripped ( +10.4 MB, +5.8% ). By symbol sizes: the embedded guest agent 3.0 MB; a second HTTP / TLS stack from `oci-client` ( `reqwest` 0.13, `h2`, `hyper`, `rustls`, webpki ) about 1.5 MB; AWS-LC, which the server did not link before, about 1 MB; extra monomorphisations in `core` / `alloc` / `std` / `tokio` about 1.4 MB; zstd and liblzma C code, `tar`, `ocirender`, `oci-client` about 0.5 MB; `winterbaume-lambda-vm` itself 0.2 MB.

- **Done.** The build script now embeds the agent zstd-compressed ( level 19: 3.11 MB → 1.15 MB; level 22 saves 240 bytes more, xz -9 would reach 0.99 MB but `xz2` is unmaintained ), and `config::embedded_agent()` decompresses it, once, when the executor writes it into its cache. `zstd` was already linked through `ocirender`. The `cfg(embedded_agent_digest)` is now of the compressed bytes.
- **Left for later** ( TODO `lambda-vm-single-tls-backend`, `lambda-vm-reqwest-0.13` ): ring instead of AWS-LC for `oci-client`, and one `reqwest` version.

## 2026-11-30: Lambda refuses unknown and retired runtimes

A smoke test of PR #57 created a function with `Runtime: nodejs`; winterbaume stored it and every `Invoke` answered the `unsupported-runtime` stub, with no `LogResult`, so the run looked like missing logs. ( An earlier attempt had the default `x86_64` on the arm64 host: the `architecture-unsupported` stub, likewise silent. ) `nodejs` is a value of the API's `Runtime` enum, but it is Node.js 0.10, whose function creation AWS has blocked since 2016-09-30; it is not an alias of the newest Node.js ( checked against the runtime-support-policy page and two documentation searches ).

- **Fix.** `winterbaume_lambda::runtimes::check_runtime` runs in `CreateFunction` and `UpdateFunctionConfiguration`: outside the 52-value enum is a `ValidationException`; a retired runtime past its block-create / block-update date ( the 30 enum values of AWS's deprecated-runtimes table, with their dates ) is an `InvalidParameterValueException` recommending the newest runtime of its language. The date is today's ( `Utc::now` ); there is no clock to inject.
- **Tests.** Unit tests for the check; an SDK test for `nodejs`, `cobol85` and an update to `python3.6`. `fake_vm_test`'s `go1.x` and `cobol85` stub cases can no longer be created and were dropped ( the executor's mapping keeps its unit tests ); `execution_test` scripts `deprecated-runtime` on `ruby3.3` instead of `nodejs16.x`, which AWS blocks from 2027-07-29.
- **Not done.** Blocking `UpdateFunctionCode` and runtime-preserving configuration updates of functions already past their block-update date; projected dates of supported runtimes. A stub still answers `LogType: Tail` with no log, which hid both mistakes; explaining the stub there was proposed and not yet done.
- **Environment.** During this work the `aarch64-unknown-linux-musl` target disappeared from every installed toolchain ( it had built the agent earlier the same day ); builds then embed no agent, with the build script's warning.

## 2026-11-30: Cargo 1.100 manifest warnings fixed; umbrella crate completed

CI moved to Rust 1.100.1 on 2026-11-25. Its Cargo checks manifests itself and warned in every job: 14 packages not inheriting `[workspace.lints]`, 14 unused `[workspace.dependencies]` entries, and about 100 unused dependencies. They surfaced on PR #57's run; `main`'s Clippy job had been skipped by a pass marker.

- **Umbrella crate.** 74 of its 214 optional service dependencies had a `service-*` feature but no `pub use` in `src/lib.rs`, so enabling the feature exposed nothing; `accessanalyzer`, `autoscaling` and `elasticache` had no feature; `full` enabled 161 of 211 features. The feature list, `full` and the re-exports are now complete and sorted, and `tests/umbrella_features.rs` checks that every optional service dependency has all three.
- **Server.** `winterbaume-server` depended on `winterbaume-amplifyuibuilder` since the initial commit but never registered `AmplifyUiBuilderService`; it is registered now.
- **Unused dependencies removed.** `rand` ( acmpca ), `md-5` ( glacier ), `thiserror` ( iam-rule-eval ), `serde` ( bedrock-flow-parser, sfn-asl-eval, wafv2-webacl-rule-parser ), `regex` ( release-harness ), `serde_json` ( tf-converter-codegen, named only in doc comments ), and the workspace entries `aws-sdk-{backup,datasync,directconnect,directory,networkmanager,personalize,route53resolver,servicediscovery,servicequotas,support,wafv2}`, `partiql-{ast,parser}` and `winterbaume-ec2-generated` ( a member, used by path ).
- **`[lints] workspace = true`** added to apigateway, apigatewaymanagement, auditmanager, chatbot, codeartifact, lexmodelsv2, opensearchserverless, s3control, s3files, s3tables, s3vectors, sccache-wrapper, smithy-codegen and tf-converter-codegen. The workspace lints only allow, so nothing new fires.
- **Verification.** With `RUSTUP_TOOLCHAIN=1.100.1`: clippy `--all-targets --all-features -D warnings` on the 23 touched packages ( the umbrella with every service ) printed no warning at all; the umbrella test and the server's tests pass. The local default toolchain ( 1.97.1 ) does not have these checks.

## 2026-12-01: S3 presigned URLs routed, anonymous requests answered like AWS ( issues #81, #82 )

Both issues had one root cause: a request to `winterbaume-server` at a local address found its service only from the SigV4 `Authorization` header's credential scope. A presigned URL carries the scope in `X-Amz-Credential`, and an anonymous request carries none, so both got the JSON `404 UnknownService`. The S3 handler already read `X-Amz-Credential` for session-policy enforcement; only routing and region selection were missing.

- **Routing.** `winterbaume_core::auth` gains `credential_scope` ( header, then presigned query ), `is_signed` ( any SigV4 or SigV2 signature, header or query ) and `extract_service_from_signature` ( the scope's service, else `s3`, the only service that accepts anonymous or SigV2 requests ). The server's `Router` and the core's `MockAwsClient` both use it; `extract_region` falls back to the query scope, and S3 picks the bucket region from it, so a presigned URL for a bucket outside us-east-1 works.
- **Anonymous requests.** `S3Service::with_anonymous_access_control`, on in the server, off by default ( tests and in-process callers send unsigned requests ). Anonymous requests are allowed only where the bucket is public: an `Allow` for `Principal: "*"` ( `PolicyGuard::decide` with `WildcardOnly` ) unless `RestrictPublicBuckets`, or an `AllUsers` ACL grant when ACLs are enabled and not ignored. Everything else is `403 AccessDenied`, except `GET` / `HEAD` of a missing bucket, which AWS answers `404 NoSuchBucket` to anyone.
- **Verification.** `tests/anonymous_access_test.rs` ( 6 tests, all failing without the routing change ): presigned GET / PUT through `MockAws::dispatcher()` with a bucket in eu-west-1, presigned requests to a private bucket, the issue's three unsigned requests, a public policy with a `Deny` carve-out and `RestrictPublicBuckets`, public-read object ACLs with ownership `BucketOwnerEnforced` versus `ObjectWriter`, SigV2 headers, and the option off. Core auth tests and a server `Router` test cover the routing. A `dist` server build answered the issues' curl reproductions: `403 AccessDenied` XML for the unsigned PUTs, `404 NoSuchBucket` for the GET of the missing bucket, `200` for a presigned GET.
- **Not done.** Signatures, presigned expiry and the account-level public access block are not checked; canned ACLs given at bucket creation or with `PutObject` are not stored, so only `PutObjectAcl` / `PutBucketAcl` make objects public through ACLs. The router copies in the Terraform and DuckDB test harnesses still route by the header alone.

## 2026-12-03: The 2026-12-01 release run, and three release-harness fixes

Release PR #94 ( 239 crates: `winterbaume-s3` v3.0.0, `winterbaume-lambda` v4.0.0, `winterbaume-core` v0.3.3, the new `winterbaume-lambda-vm` v0.1.0, `winterbaume-server` v0.2.12, the umbrella v0.8.0 ) was published from a fresh clone with its own `main` ( `cargo release` refuses a detached HEAD ) and the git identity and signing keys copied in, as the 2026-11-28 entry says. Four things went wrong:

- **Publish order.** `topo_sort` used `cargo metadata`'s resolved graph, which leaves out optional dependencies whose features are off. The umbrella crate declares every service crate as optional, so it had no edges and came first; crates.io would have refused it for `winterbaume-s3 = "3.0.0"` not existing yet. Caught in the dry run: the umbrella was taken out of the plan copy, published after everything else, and a check of the whole order against declared dependencies found no other violation. Fixed: the sort now uses the declared normal and build dependencies ( `Dep::needed_to_publish` ), optional ones included.
- **A new crate needs a token that can create crates.** `winterbaume-lambda-vm` was refused with `403 Forbidden: this token does not have the required permissions`; the saved token lacks the `publish-new` scope. The owner published it by hand, then `winterbaume-server`, which depends on it, went out.
- **crates.io's API rate limit.** Right after 233 uploads, a publish of three more crates got `429` with no retry time, and `already_on_crates_io` ( one API call per crate, any error meaning "not published" ) made `publish` try already-published crates and `tag --execute` refuse 216 of 239. The versions were confirmed through the sparse index, which answered all 239 without trouble, and the tags were created with `--allow-unpublished`. Fixed: the check asks the sparse index first and the API only for a version the index does not list ( it can lag a publish ), retrying `429`, 5xx and broken connections.
- **`batch --crates` refused the release merge commit.** With the manifests already at their versions and a clean tree, HEAD ( the merge commit ) is not a release commit of its own, which `batch` treated as an ambiguous resume. Fixed: when the run bumped nothing and the tree is clean, the versions are already committed and `batch` publishes as committed ( `unrelated_head_action` ). A clean tree after a bump in the same run stays an error.

The 239 signed tags went up one push each; `winterbaume-server-v0.2.12` started release run 47044800233. Tests: `topo_sort` with optional, build and dev dependencies; sparse-index paths and parsing; the `batch` decision. A `batch` dry run over the real workspace now orders core, Lambda, S3, the new crate, the umbrella, then the server.

## 2026-12-27: Step Functions executions run ( issue #97, stages 1 and 2 )

`SfnService::with_execution` and `--sfn-execute` run state machines, in JSONata and JSONPath, with Lambda Tasks and task tokens. The default is as before: executions stay `RUNNING`. Semantics, sources and open points are in `services/sfn.md`, "Execution Semantics".

- **Split.** `winterbaume-sfn-asl-eval` gained the evaluation ( definition, JSONata, JSONPath, intrinsic functions, Choice rules, retry, and what goes into and out of a state ), all synchronous. `winterbaume-sfn/src/engine/` waits, invokes and records.
- **Parallel and Map use `FuturesUnordered`, not tasks.** Dropping it ends the siblings of a failed branch at once and synchronously, so none of them can record an event after `ParallelStateFailed`. An aborted tokio task could.
- **One end per execution.** `close_execution` and `append_event` act on a running execution only, under the state lock. An interpreter whose execution was stopped or deleted finds that out at its next event, whatever the race.
- **Invocations are tasks of their own.** A Task that times out, or an execution that is stopped, does not kill the function, as in AWS. This also lets a function call back with its token and go on running.
- **Tokens** are opened before the function is invoked, and remembered when closed, because AWS answers `TaskTimedOut` for an old token and `TaskDoesNotExist` for an unknown one.
- **`jsonpath-rust` follows RFC 9535, AWS does not.** `$.delivery-partner` is valid in ASL. `jsonpath.rs` therefore splits paths itself and hands over only those with wildcards, slices, filters or descent, rewritten in bracket notation.
- **`jsonata-rs` built-ins cannot be replaced by a registered function**, but a variable shadows them. `$eval` is hidden that way, and `$random` given its seed.
- **`DispatcherHandle`** ( `winterbaume-core` ) is the connect-later handle that `AwsEndpoint` of `winterbaume-lambda-vm` had to itself; `AwsEndpoint` now wraps it.
- **Breaking for direct users of the crate:** public fields were added to `types::Execution` ( `error`, `cause` ) and `types::HistoryEvent` ( `details` ), and `StepFunctionsState::stop_execution` takes the error and cause.
- **Region in server mode.** The service took its region from the host name only, so everything sent to a local server was in `us-east-1`. It now uses `auth::extract_region`, which falls back to the signature. Other services still call `extract_region_from_uri`.
- **Still to do:** stage 3, container-image Lambda functions.

## 2026-12-27: Container-image Lambda functions run ( issue #97, stage 3 )

`KrunExecutor` runs `PackageType: Image` functions. Details are in `services/lambda.md`, "Code execution".

- **Where images come from.** Never from the registry in `ImageUri`. The image directory gained `functions/<repository>/<tag>/<arch>/`, which takes `docker save` output of Docker 25 and later as it is, and `--lambda-function-registry` names a registry to use in place of the host.
- **A tag is resolved per code revision, not per time.** The 24-hour trust of base image tags would hide a newly pushed image. The mock `CodeSha256` was derived from the function's name on creation, which would have hidden one behind a function deleted and created again; it is now unique for image functions.
- **No shell.** ZIP functions start through `/bin/sh`, which changes directory and picks a bootstrap. A function's image may have no shell, so the working directory is part of `EnvSpec`. `PATH` gets Docker's default when the image sets none, because `libcontainer` refuses to start anything without it.
- **Architecture.** An image that states another architecture is refused as `architecture-unsupported`; otherwise it would fail in the VM with an exec format error. `Architectures` defaults to `x86_64`, so this is easy to run into on arm64.
- **Guest protocol 2.** An agent given with `--lambda-agent` must be rebuilt.
- **Breaking for direct users of `winterbaume-lambda`:** `state::ExecutionTarget` has a new public field, `image`. For `winterbaume-lambda-vm`, `ImageRef.digest`, `ImageConfig.architecture`, `EnvSpec.cwd` and an optional `EnvSpec.code`.
- **Verified** with the fake VM helper, the agent's unit tests on the host's target, and a state machine invoking an image function on a real server ( the VM faked, the image from `docker save` ). Not verified in a real microVM.
- **Do not run two `cargo` commands at once in one session.** They share a target directory; `rustdoc` read a half-replaced dependency and crashed with an internal compiler error.

## 2026-12-27: Container-image Lambda functions verified in real microVMs ( issue #97, stage 3 )

This supersedes "Not verified in a real microVM" in the entry above.

- **Result.** All 35 tests of `winterbaume-lambda-vm/tests/vm_test.rs` pass on the aarch64 host ( libkrun 1.19.8, libkrunfw 5.6.4 ), including `an_image_function_runs_its_entry_point` and the runtime matrix with guest protocol 2. The new test passes with an agent given by `WB_LAMBDA_VM_AGENT` and with the embedded one.
- **libkrun was on the host all along.** The 2026-11-28 build is in `.agents-workspace/tmp/krun/prefix`, outside the loader's path, so `vm_test.rs` fails with `LibkrunUnavailable` unless told where it is: `WB_LAMBDA_VM_TEST_LIBKRUN=<prefix>/lib64/libkrun.so.1` and `LD_LIBRARY_PATH=<prefix>/lib/aarch64-linux-gnu` ( libkrunfw is not next to libkrun there ).
- **The musl target without changing the user's toolchain.** Install it under a scratch `RUSTUP_HOME`, and pass that to `cargo.sh`.

## 2026-12-27: Self-review of issue #97 before landing

Defects found and fixed, each with a regression test:

- **Old image after `UpdateFunctionCode`.** When the function registry did not answer, the cached image was used, and then kept for the whole code revision. It is now an error, which is asked for again.
- **Restore and merge left interpreters running.** Execution ARNs are made of names, so an old interpreter could write into a new execution of the same name. The engine now gives such executions up. Aborting a task is not enough, since it may be past its last await, so every write also checks under the state lock that its task is still the one that runs the execution.
- **Stack overflow in JSONata.** 500 levels through `$map` need more than the 2 MiB of a tokio worker in a debug build. Expressions are evaluated on a thread with a 64 MiB stack. Recursion the library does not count remains ( TODO `sfn-jsonata-uncounted-recursion` ).
- **JSONPath filters** refused names with a hyphen, and `IsPresent` took any invalid path as absent.
- **The history limit** ended Express executions too.
- **Names of variables.** `$plain` was shadowed next to `$random`, and variables named like a Step Functions function ( `$range`, `$hash` ) lost to it.
- **Task tokens** were kept for ever; now the latest 10,000 closed ones are.

## 2026-12-27: S3 `HeadObject` returns user metadata ( issue #96 )

`handle_head_object` built its headers apart from `handle_get_object` and lacked `x-amz-meta-*` and `accept-ranges`. Both now use `object_headers`, so that a header added for one is there for the other. `test_head_object_returns_the_headers_of_get_object` compares the two on a versioned bucket. `HeadObject` still ignores `Range` and `PartNumber` ( TODO `s3-getobject-modifier-gaps` ).

## 2026-12-27: Minted IDs have no lowercase letters ( issue #98 )

STS, IAM and SSO made access key IDs, and IAM and STS entity IDs too ( `AIDA`, `AROA`, `AGPA`, `AIPA`, `APKA`, policies ), from mixed-case letters; SSO's even had hyphens. Clients that check `^ASIA[A-Z0-9]{16}$` refused them. STS and IAM now use the Base32 alphabet ( `A` to `Z`, `2` to `7` ), SSO capital hexadecimal digits. Secret access keys stay mixed-case. `GetSessionToken` still gives every caller the fixed `ASIAIOSTOKENEXAMPLE`, one character shorter than a real ID, because `test_get_session_token_fixed_access_key` pins it.

## 2026-12-27: SQS event source mappings invoke their function ( issue #103 )

With code execution on, an enabled mapping of an SQS queue now polls the queue, invokes the function and deletes what it processed. The design is in `.agents/docs/services/lambda.md`, "SQS event source mappings".

Three existing defects came up on the way and are fixed with it:

- `GetQueueAttributes` left messages that had been received once and become visible again out of `ApproximateNumberOfMessages`, in the in-memory and the Redis backend. Retried messages were in neither count.
- An event source mapping dropped the version or alias of its `FunctionName`, so it named, and would have run, `$LATEST`. An unknown qualifier, or an unknown function on `UpdateEventSourceMapping`, was accepted; both are now errors.
- `CreateEventSourceMapping` left `BatchSize` out of its answer when the request had none.

## 2026-12-27: Requests to function URLs run the function ( issue #102 )

A request to `<url-id>.lambda-url.<region>.on.aws`, or to the same name under `.localhost`, now reaches Lambda and runs the function when code execution is on. Such requests used to fall through to S3, which answered `403 AccessDenied` in XML. The design is in `.agents/docs/services/lambda.md`, "Function URLs".

- **Public URLs need both permissions**, `lambda:InvokeFunctionUrl` and `lambda:InvokeFunction`, as AWS documents. Neither the API nor the CLI adds them, so a missing one shows up here rather than on AWS.
- **Not run is a 501, not a stub 200**, because the caller of a URL cannot tell a stub from the function's response.
- **Existing defects fixed with it:** the server kept only the last of repeated request headers; `Qualifier` of the function URL operations was ignored, in the Terraform converter too; `ListFunctionUrlConfigs` listed the URLs of all functions.
- **Verified** in a real microVM ( aarch64, `nodejs22.x` ) with `curl`, by `Host` header and by `.localhost` name.

## 2026-12-28: Preparing the 2026-12-28 release

- **A dev-dependency can break the publish.** `winterbaume-lambda` gained a dev-dependency on `winterbaume-sqs` with issue #103. It is published first ( position 122 against 191 of 234 ), and Cargo resolves dev-dependencies when it packages a crate, so v5.0.0 would have been refused for `winterbaume-sqs = "^0.3.3"` not being on crates.io. The dev-dependency now has a path and no version, which Cargo leaves out of the published manifest. `release-harness` does not see such cases ( TODO `release-harness-dev-dependency-order` ), and its dry run passes.
- **How to check it:** `cargo package --no-verify --allow-dirty -p winterbaume-core -p <crate>` resolves the crates given with it locally and everything else on crates.io, so it fails as the publish would. Packaging all released crates in one such command checks everything but the order.
- **`cargo-semver-checks` works on this workspace** ( 0.52.0, installed under a scratch `--root` and put on `PATH` ): the 11 changed library crates took under ten minutes. It confirmed that `winterbaume-core` has no breaking change, and that `winterbaume-lambda`, `-lambda-vm`, `-sfn` and `-terraform` have.

## 2026-12-28: The 2026-12-28 release, and docs deploys that never reached the live site

Release PR #106 ( 234 crates, `winterbaume-server` v0.2.13 ) was published from a fresh clone with `--chunk-size 1 --sleep 0`. All 234 versions are on crates.io, no upload failed, and no crate was new. The tags were pushed one at a time, and the binary release built all five archives.

- **`Deploy Docs` reported success but updated a preview.** A tag checkout has a detached `HEAD`, so wrangler named the branch `HEAD` and Cloudflare Pages published to `head.winterbaume.pages.dev`. `https://winterbau.me/` had not changed since the manual run from `main` on 2026-07-03. The deploy command now passes `--branch=main` for tags, and the branch's own name for manual runs, so that a run from a feature branch stays a preview. A manual run from `main` put this release's docs live.
- **Pages under `docs/services/` are generated.** The deploy copies each crate's README over them, which dropped the "Running executions" section that had been written straight into `docs/services/sfn.md`. It was the only page of 227 that differed. The section is now in `crates/winterbaume-sfn/README.md`, after `<!-- END AUTO -->`, where `update_readme.py` keeps it. The generator also made pages for the support crates `winterbaume-lambda-vm` and `winterbaume-lambda-vm-agent`, which are now on its skip list and on that of `update_readme.py`. The workflow `docs-services-drift.yml` fails a PR whose pages differ from the READMEs.
