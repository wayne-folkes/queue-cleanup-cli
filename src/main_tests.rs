// main_tests.rs
use super::*;
use aws_sdk_sqs as sqs;

#[tokio::test]
async fn test_should_delete_queue() {
  assert_eq!(should_delete_queue("prod-app-blue-celery_00fd2e75536e-celery-pidbox"), true);
  assert_eq!(should_delete_queue("prod-app-blue-celery_00fd2e75536e-celery-worker"), false);
  assert_eq!(should_delete_queue("pidbox"), true);
}

// #[tokio::test]
// async fn test_mock_delete_queue() {
//   let config = aws_config::from_env();
//   let sdk_config: &SdkConfig = &config.into(); // Fix: Pass a reference to SdkConfig
//   let client = sqs::Client::new(sdk_config);
//   // ... rest of your test code ...
// }
