//! Winterbaume umbrella crate.
//!
//! Re-exports every winterbaume service crate behind a Cargo feature flag.
//! Enable individual services in your `Cargo.toml`, for example:
//!
//! ```toml
//! [dependencies]
//! winterbaume = { version = "0.1.0", features = ["service-s3", "service-dynamodb"] }
//! ```
//!
//! Enable every service at once with the `full` feature:
//!
//! ```toml
//! winterbaume = { version = "0.1.0", features = ["full"] }
//! ```

#[cfg(feature = "service-accessanalyzer")]
pub use winterbaume_accessanalyzer as accessanalyzer;
#[cfg(feature = "service-account")]
pub use winterbaume_account as account;
#[cfg(feature = "service-acm")]
pub use winterbaume_acm as acm;
#[cfg(feature = "service-acmpca")]
pub use winterbaume_acmpca as acmpca;
#[cfg(feature = "service-aiops")]
pub use winterbaume_aiops as aiops;
#[cfg(feature = "service-amp")]
pub use winterbaume_amp as amp;
#[cfg(feature = "service-amplify")]
pub use winterbaume_amplify as amplify;
#[cfg(feature = "service-amplifybackend")]
pub use winterbaume_amplifybackend as amplifybackend;
#[cfg(feature = "service-amplifyuibuilder")]
pub use winterbaume_amplifyuibuilder as amplifyuibuilder;
#[cfg(feature = "service-apigateway")]
pub use winterbaume_apigateway as apigateway;
#[cfg(feature = "service-apigatewaymanagement")]
pub use winterbaume_apigatewaymanagement as apigatewaymanagement;
#[cfg(feature = "service-apigatewayv2")]
pub use winterbaume_apigatewayv2 as apigatewayv2;
#[cfg(feature = "service-appconfig")]
pub use winterbaume_appconfig as appconfig;
#[cfg(feature = "service-appconfigdata")]
pub use winterbaume_appconfigdata as appconfigdata;
#[cfg(feature = "service-appfabric")]
pub use winterbaume_appfabric as appfabric;
#[cfg(feature = "service-appflow")]
pub use winterbaume_appflow as appflow;
#[cfg(feature = "service-appintegrations")]
pub use winterbaume_appintegrations as appintegrations;
#[cfg(feature = "service-applicationautoscaling")]
pub use winterbaume_applicationautoscaling as applicationautoscaling;
#[cfg(feature = "service-applicationcostprofiler")]
pub use winterbaume_applicationcostprofiler as applicationcostprofiler;
#[cfg(feature = "service-applicationdiscoveryservice")]
pub use winterbaume_applicationdiscoveryservice as applicationdiscoveryservice;
#[cfg(feature = "service-applicationinsights")]
pub use winterbaume_applicationinsights as applicationinsights;
#[cfg(feature = "service-applicationsignals")]
pub use winterbaume_applicationsignals as applicationsignals;
#[cfg(feature = "service-appmesh")]
pub use winterbaume_appmesh as appmesh;
#[cfg(feature = "service-apprunner")]
pub use winterbaume_apprunner as apprunner;
#[cfg(feature = "service-appsync")]
pub use winterbaume_appsync as appsync;
#[cfg(feature = "service-arczonalshift")]
pub use winterbaume_arczonalshift as arczonalshift;
#[cfg(feature = "service-artifact")]
pub use winterbaume_artifact as artifact;
#[cfg(feature = "service-athena")]
pub use winterbaume_athena as athena;
#[cfg(feature = "service-auditmanager")]
pub use winterbaume_auditmanager as auditmanager;
#[cfg(feature = "service-autoscaling")]
pub use winterbaume_autoscaling as autoscaling;
#[cfg(feature = "service-autoscalingplans")]
pub use winterbaume_autoscalingplans as autoscalingplans;
#[cfg(feature = "service-backup")]
pub use winterbaume_backup as backup;
#[cfg(feature = "service-backupgateway")]
pub use winterbaume_backupgateway as backupgateway;
#[cfg(feature = "service-backupsearch")]
pub use winterbaume_backupsearch as backupsearch;
#[cfg(feature = "service-batch")]
pub use winterbaume_batch as batch;
#[cfg(feature = "service-bcmdashboards")]
pub use winterbaume_bcmdashboards as bcmdashboards;
#[cfg(feature = "service-bcmdataexports")]
pub use winterbaume_bcmdataexports as bcmdataexports;
#[cfg(feature = "service-bcmrecommendedactions")]
pub use winterbaume_bcmrecommendedactions as bcmrecommendedactions;
#[cfg(feature = "service-bedrock")]
pub use winterbaume_bedrock as bedrock;
#[cfg(feature = "service-bedrockagent")]
pub use winterbaume_bedrockagent as bedrockagent;
#[cfg(feature = "service-billing")]
pub use winterbaume_billing as billing;
#[cfg(feature = "service-braket")]
pub use winterbaume_braket as braket;
#[cfg(feature = "service-budgets")]
pub use winterbaume_budgets as budgets;
#[cfg(feature = "service-chatbot")]
pub use winterbaume_chatbot as chatbot;
#[cfg(feature = "service-chimesdkmeetings")]
pub use winterbaume_chimesdkmeetings as chimesdkmeetings;
#[cfg(feature = "service-cloud9")]
pub use winterbaume_cloud9 as cloud9;
#[cfg(feature = "service-clouddirectory")]
pub use winterbaume_clouddirectory as clouddirectory;
#[cfg(feature = "service-cloudformation")]
pub use winterbaume_cloudformation as cloudformation;
#[cfg(feature = "service-cloudfront")]
pub use winterbaume_cloudfront as cloudfront;
#[cfg(feature = "service-cloudfrontkeyvaluestore")]
pub use winterbaume_cloudfrontkeyvaluestore as cloudfrontkeyvaluestore;
#[cfg(feature = "service-cloudhsmv2")]
pub use winterbaume_cloudhsmv2 as cloudhsmv2;
#[cfg(feature = "service-cloudsearchdomain")]
pub use winterbaume_cloudsearchdomain as cloudsearchdomain;
#[cfg(feature = "service-cloudtrail")]
pub use winterbaume_cloudtrail as cloudtrail;
#[cfg(feature = "service-cloudtraildata")]
pub use winterbaume_cloudtraildata as cloudtraildata;
#[cfg(feature = "service-cloudwatch")]
pub use winterbaume_cloudwatch as cloudwatch;
#[cfg(feature = "service-cloudwatchlogs")]
pub use winterbaume_cloudwatchlogs as cloudwatchlogs;
#[cfg(feature = "service-codeartifact")]
pub use winterbaume_codeartifact as codeartifact;
#[cfg(feature = "service-codebuild")]
pub use winterbaume_codebuild as codebuild;
#[cfg(feature = "service-codecommit")]
pub use winterbaume_codecommit as codecommit;
#[cfg(feature = "service-codedeploy")]
pub use winterbaume_codedeploy as codedeploy;
#[cfg(feature = "service-codegurureviewer")]
pub use winterbaume_codegurureviewer as codegurureviewer;
#[cfg(feature = "service-codegurusecurity")]
pub use winterbaume_codegurusecurity as codegurusecurity;
#[cfg(feature = "service-codepipeline")]
pub use winterbaume_codepipeline as codepipeline;
#[cfg(feature = "service-codestarnotifications")]
pub use winterbaume_codestarnotifications as codestarnotifications;
#[cfg(feature = "service-cognitoidentity")]
pub use winterbaume_cognitoidentity as cognitoidentity;
#[cfg(feature = "service-cognitoidentityprovider")]
pub use winterbaume_cognitoidentityprovider as cognitoidentityprovider;
#[cfg(feature = "service-cognitosync")]
pub use winterbaume_cognitosync as cognitosync;
#[cfg(feature = "service-comprehend")]
pub use winterbaume_comprehend as comprehend;
#[cfg(feature = "service-config")]
pub use winterbaume_config as config;
#[cfg(feature = "service-connect")]
pub use winterbaume_connect as connect;
#[cfg(feature = "service-connectcampaigns")]
pub use winterbaume_connectcampaigns as connectcampaigns;
#[cfg(feature = "service-connectcontactlens")]
pub use winterbaume_connectcontactlens as connectcontactlens;
#[cfg(feature = "service-connectparticipant")]
pub use winterbaume_connectparticipant as connectparticipant;
#[cfg(feature = "service-controlcatalog")]
pub use winterbaume_controlcatalog as controlcatalog;
#[cfg(feature = "service-costandusagereport")]
pub use winterbaume_costandusagereport as costandusagereport;
#[cfg(feature = "service-costexplorer")]
pub use winterbaume_costexplorer as costexplorer;
#[cfg(feature = "service-costoptimizationhub")]
pub use winterbaume_costoptimizationhub as costoptimizationhub;
#[cfg(feature = "service-databrew")]
pub use winterbaume_databrew as databrew;
#[cfg(feature = "service-datapipeline")]
pub use winterbaume_datapipeline as datapipeline;
#[cfg(feature = "service-datasync")]
pub use winterbaume_datasync as datasync;
#[cfg(feature = "service-dax")]
pub use winterbaume_dax as dax;
#[cfg(feature = "service-directconnect")]
pub use winterbaume_directconnect as directconnect;
#[cfg(feature = "service-directory")]
pub use winterbaume_directory as directory;
#[cfg(feature = "service-dlm")]
pub use winterbaume_dlm as dlm;
#[cfg(feature = "service-dsql")]
pub use winterbaume_dsql as dsql;
#[cfg(feature = "service-dynamodb")]
pub use winterbaume_dynamodb as dynamodb;
#[cfg(feature = "service-dynamodbstreams")]
pub use winterbaume_dynamodbstreams as dynamodbstreams;
#[cfg(feature = "service-ebs")]
pub use winterbaume_ebs as ebs;
#[cfg(feature = "service-ec2instanceconnect")]
pub use winterbaume_ec2instanceconnect as ec2instanceconnect;
#[cfg(feature = "service-ecr")]
pub use winterbaume_ecr as ecr;
#[cfg(feature = "service-ecs")]
pub use winterbaume_ecs as ecs;
#[cfg(feature = "service-efs")]
pub use winterbaume_efs as efs;
#[cfg(feature = "service-eks")]
pub use winterbaume_eks as eks;
#[cfg(feature = "service-elasticache")]
pub use winterbaume_elasticache as elasticache;
#[cfg(feature = "service-elasticbeanstalk")]
pub use winterbaume_elasticbeanstalk as elasticbeanstalk;
#[cfg(feature = "service-elasticloadbalancing")]
pub use winterbaume_elasticloadbalancing as elasticloadbalancing;
#[cfg(feature = "service-elasticloadbalancingv2")]
pub use winterbaume_elasticloadbalancingv2 as elasticloadbalancingv2;
#[cfg(feature = "service-emr")]
pub use winterbaume_emr as emr;
#[cfg(feature = "service-emrcontainers")]
pub use winterbaume_emrcontainers as emrcontainers;
#[cfg(feature = "service-emrserverless")]
pub use winterbaume_emrserverless as emrserverless;
#[cfg(feature = "service-eventbridge")]
pub use winterbaume_eventbridge as eventbridge;
#[cfg(feature = "service-firehose")]
pub use winterbaume_firehose as firehose;
#[cfg(feature = "service-fis")]
pub use winterbaume_fis as fis;
#[cfg(feature = "service-forecast")]
pub use winterbaume_forecast as forecast;
#[cfg(feature = "service-freetier")]
pub use winterbaume_freetier as freetier;
#[cfg(feature = "service-fsx")]
pub use winterbaume_fsx as fsx;
#[cfg(feature = "service-glacier")]
pub use winterbaume_glacier as glacier;
#[cfg(feature = "service-glue")]
pub use winterbaume_glue as glue;
#[cfg(feature = "service-greengrass")]
pub use winterbaume_greengrass as greengrass;
#[cfg(feature = "service-guardduty")]
pub use winterbaume_guardduty as guardduty;
#[cfg(feature = "service-iam")]
pub use winterbaume_iam as iam;
#[cfg(feature = "service-identitystore")]
pub use winterbaume_identitystore as identitystore;
#[cfg(feature = "service-inspector2")]
pub use winterbaume_inspector2 as inspector2;
#[cfg(feature = "service-iot")]
pub use winterbaume_iot as iot;
#[cfg(feature = "service-iotdataplane")]
pub use winterbaume_iotdataplane as iotdataplane;
#[cfg(feature = "service-ivs")]
pub use winterbaume_ivs as ivs;
#[cfg(feature = "service-kafka")]
pub use winterbaume_kafka as kafka;
#[cfg(feature = "service-kinesis")]
pub use winterbaume_kinesis as kinesis;
#[cfg(feature = "service-kinesisanalyticsv2")]
pub use winterbaume_kinesisanalyticsv2 as kinesisanalyticsv2;
#[cfg(feature = "service-kinesisvideo")]
pub use winterbaume_kinesisvideo as kinesisvideo;
#[cfg(feature = "service-kinesisvideoarchivedmedia")]
pub use winterbaume_kinesisvideoarchivedmedia as kinesisvideoarchivedmedia;
#[cfg(feature = "service-kms")]
pub use winterbaume_kms as kms;
#[cfg(feature = "service-lakeformation")]
pub use winterbaume_lakeformation as lakeformation;
#[cfg(feature = "service-lambda")]
pub use winterbaume_lambda as lambda;
#[cfg(feature = "service-lexmodelsv2")]
pub use winterbaume_lexmodelsv2 as lexmodelsv2;
#[cfg(feature = "service-macie2")]
pub use winterbaume_macie2 as macie2;
#[cfg(feature = "service-managedblockchain")]
pub use winterbaume_managedblockchain as managedblockchain;
#[cfg(feature = "service-marketplacemetering")]
pub use winterbaume_marketplacemetering as marketplacemetering;
#[cfg(feature = "service-mediaconnect")]
pub use winterbaume_mediaconnect as mediaconnect;
#[cfg(feature = "service-medialive")]
pub use winterbaume_medialive as medialive;
#[cfg(feature = "service-mediapackage")]
pub use winterbaume_mediapackage as mediapackage;
#[cfg(feature = "service-mediapackagev2")]
pub use winterbaume_mediapackagev2 as mediapackagev2;
#[cfg(feature = "service-mediastore")]
pub use winterbaume_mediastore as mediastore;
#[cfg(feature = "service-mediastoredata")]
pub use winterbaume_mediastoredata as mediastoredata;
#[cfg(feature = "service-memorydb")]
pub use winterbaume_memorydb as memorydb;
#[cfg(feature = "service-mq")]
pub use winterbaume_mq as mq;
#[cfg(feature = "service-networkfirewall")]
pub use winterbaume_networkfirewall as networkfirewall;
#[cfg(feature = "service-networkmanager")]
pub use winterbaume_networkmanager as networkmanager;
#[cfg(feature = "service-opensearch")]
pub use winterbaume_opensearch as opensearch;
#[cfg(feature = "service-opensearchserverless")]
pub use winterbaume_opensearchserverless as opensearchserverless;
#[cfg(feature = "service-organizations")]
pub use winterbaume_organizations as organizations;
#[cfg(feature = "service-osis")]
pub use winterbaume_osis as osis;
#[cfg(feature = "service-panorama")]
pub use winterbaume_panorama as panorama;
#[cfg(feature = "service-pcaconnectorscep")]
pub use winterbaume_pcaconnectorscep as pcaconnectorscep;
#[cfg(feature = "service-personalize")]
pub use winterbaume_personalize as personalize;
#[cfg(feature = "service-personalizeevents")]
pub use winterbaume_personalizeevents as personalizeevents;
#[cfg(feature = "service-personalizeruntime")]
pub use winterbaume_personalizeruntime as personalizeruntime;
#[cfg(feature = "service-pi")]
pub use winterbaume_pi as pi;
#[cfg(feature = "service-pinpoint")]
pub use winterbaume_pinpoint as pinpoint;
#[cfg(feature = "service-pinpointsmsvoice")]
pub use winterbaume_pinpointsmsvoice as pinpointsmsvoice;
#[cfg(feature = "service-pipes")]
pub use winterbaume_pipes as pipes;
#[cfg(feature = "service-polly")]
pub use winterbaume_polly as polly;
#[cfg(feature = "service-pricing")]
pub use winterbaume_pricing as pricing;
#[cfg(feature = "service-quicksight")]
pub use winterbaume_quicksight as quicksight;
#[cfg(feature = "service-ram")]
pub use winterbaume_ram as ram;
#[cfg(feature = "service-rbin")]
pub use winterbaume_rbin as rbin;
#[cfg(feature = "service-rds")]
pub use winterbaume_rds as rds;
#[cfg(feature = "service-rdsdata")]
pub use winterbaume_rdsdata as rdsdata;
#[cfg(feature = "service-redshift")]
pub use winterbaume_redshift as redshift;
#[cfg(feature = "service-redshiftdata")]
pub use winterbaume_redshiftdata as redshiftdata;
#[cfg(feature = "service-rekognition")]
pub use winterbaume_rekognition as rekognition;
#[cfg(feature = "service-resiliencehub")]
pub use winterbaume_resiliencehub as resiliencehub;
#[cfg(feature = "service-resourcegroups")]
pub use winterbaume_resourcegroups as resourcegroups;
#[cfg(feature = "service-resourcegroupstagging")]
pub use winterbaume_resourcegroupstagging as resourcegroupstagging;
#[cfg(feature = "service-route53")]
pub use winterbaume_route53 as route53;
#[cfg(feature = "service-route53domains")]
pub use winterbaume_route53domains as route53domains;
#[cfg(feature = "service-route53recoverycluster")]
pub use winterbaume_route53recoverycluster as route53recoverycluster;
#[cfg(feature = "service-route53resolver")]
pub use winterbaume_route53resolver as route53resolver;
#[cfg(feature = "service-s3")]
pub use winterbaume_s3 as s3;
#[cfg(feature = "service-s3files")]
pub use winterbaume_s3files as s3files;
#[cfg(feature = "service-s3outposts")]
pub use winterbaume_s3outposts as s3outposts;
#[cfg(feature = "service-sagemaker")]
pub use winterbaume_sagemaker as sagemaker;
#[cfg(feature = "service-sagemakermetrics")]
pub use winterbaume_sagemakermetrics as sagemakermetrics;
#[cfg(feature = "service-sagemakerruntime")]
pub use winterbaume_sagemakerruntime as sagemakerruntime;
#[cfg(feature = "service-savingsplans")]
pub use winterbaume_savingsplans as savingsplans;
#[cfg(feature = "service-scheduler")]
pub use winterbaume_scheduler as scheduler;
#[cfg(feature = "service-secretsmanager")]
pub use winterbaume_secretsmanager as secretsmanager;
#[cfg(feature = "service-securityhub")]
pub use winterbaume_securityhub as securityhub;
#[cfg(feature = "service-servicecatalog")]
pub use winterbaume_servicecatalog as servicecatalog;
#[cfg(feature = "service-servicecatalogappregistry")]
pub use winterbaume_servicecatalogappregistry as servicecatalogappregistry;
#[cfg(feature = "service-servicediscovery")]
pub use winterbaume_servicediscovery as servicediscovery;
#[cfg(feature = "service-servicequotas")]
pub use winterbaume_servicequotas as servicequotas;
#[cfg(feature = "service-ses")]
pub use winterbaume_ses as ses;
#[cfg(feature = "service-sesv2")]
pub use winterbaume_sesv2 as sesv2;
#[cfg(feature = "service-sfn")]
pub use winterbaume_sfn as sfn;
#[cfg(feature = "service-shield")]
pub use winterbaume_shield as shield;
#[cfg(feature = "service-signer")]
pub use winterbaume_signer as signer;
#[cfg(feature = "service-simpledbv2")]
pub use winterbaume_simpledbv2 as simpledbv2;
#[cfg(feature = "service-simspaceweaver")]
pub use winterbaume_simspaceweaver as simspaceweaver;
#[cfg(feature = "service-snowdevicemanagement")]
pub use winterbaume_snowdevicemanagement as snowdevicemanagement;
#[cfg(feature = "service-sns")]
pub use winterbaume_sns as sns;
#[cfg(feature = "service-sqs")]
pub use winterbaume_sqs as sqs;
#[cfg(feature = "service-ssm")]
pub use winterbaume_ssm as ssm;
#[cfg(feature = "service-ssmquicksetup")]
pub use winterbaume_ssmquicksetup as ssmquicksetup;
#[cfg(feature = "service-sso")]
pub use winterbaume_sso as sso;
#[cfg(feature = "service-ssoadmin")]
pub use winterbaume_ssoadmin as ssoadmin;
#[cfg(feature = "service-sts")]
pub use winterbaume_sts as sts;
#[cfg(feature = "service-support")]
pub use winterbaume_support as support;
#[cfg(feature = "service-supportapp")]
pub use winterbaume_supportapp as supportapp;
#[cfg(feature = "service-swf")]
pub use winterbaume_swf as swf;
#[cfg(feature = "service-synthetics")]
pub use winterbaume_synthetics as synthetics;
#[cfg(feature = "service-taxsettings")]
pub use winterbaume_taxsettings as taxsettings;
#[cfg(feature = "service-textract")]
pub use winterbaume_textract as textract;
#[cfg(feature = "service-timestreaminfluxdb")]
pub use winterbaume_timestreaminfluxdb as timestreaminfluxdb;
#[cfg(feature = "service-timestreamquery")]
pub use winterbaume_timestreamquery as timestreamquery;
#[cfg(feature = "service-timestreamwrite")]
pub use winterbaume_timestreamwrite as timestreamwrite;
#[cfg(feature = "service-transcribe")]
pub use winterbaume_transcribe as transcribe;
#[cfg(feature = "service-transfer")]
pub use winterbaume_transfer as transfer;
#[cfg(feature = "service-trustedadvisor")]
pub use winterbaume_trustedadvisor as trustedadvisor;
#[cfg(feature = "service-vpclattice")]
pub use winterbaume_vpclattice as vpclattice;
#[cfg(feature = "service-wafv2")]
pub use winterbaume_wafv2 as wafv2;
#[cfg(feature = "service-workspaces")]
pub use winterbaume_workspaces as workspaces;
#[cfg(feature = "service-workspacesweb")]
pub use winterbaume_workspacesweb as workspacesweb;
#[cfg(feature = "service-xray")]
pub use winterbaume_xray as xray;
