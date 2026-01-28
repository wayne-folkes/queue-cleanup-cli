# queue-cleanup-cli

A command-line tool to clean up AWS SQS queues.

## Description

This tool connects to an AWS account, lists all SQS queues, and deletes queues whose names end with "pidbox". It keeps a running count of queues to be deleted and queues to be kept, and prints this information to the console.

**Note:** Currently, the tool only performs a mock deletion, printing the URLs of the queues that would be deleted.

## Requirements

*   Rust
*   AWS account with configured credentials

## Installation

1.  Clone the repository:
    ```bash
    git clone <repository-url>
    ```
2.  Navigate to the project directory:
    ```bash
    cd queue-cleanup-cli
    ```
3.  Build the project:
    ```bash
    cargo build --release
    ```

## Usage

To run the tool, execute the following command:

```bash
cargo run
```

## Configuration

The tool uses the default AWS credential provider chain. You can configure your credentials in one of the following ways:

*   **Environment Variables**:
    ```bash
    export AWS_ACCESS_KEY_ID=YOUR_ACCESS_KEY
    export AWS_SECRET_ACCESS_KEY=YOUR_SECRET_KEY
    export AWS_REGION=YOUR_REGION
    ```
*   **Shared Credentials File**:
    Create a file at `~/.aws/credentials` with the following format:
    ```ini
    [default]
    aws_access_key_id = YOUR_ACCESS_KEY
    aws_secret_access_key = YOUR_SECRET_KEY
    ```
    And a file at `~/.aws/config` with:
    ```ini
    [default]
    region = YOUR_REGION
    ```

For more information on configuring AWS credentials, see the [AWS SDK for Rust documentation](https://docs.aws.amazon.com/sdk-for-rust/latest/dg/credentials.html).
