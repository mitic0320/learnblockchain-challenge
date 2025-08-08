# pow-hash-cli

This project is a command line application that calculates hashes in a loop to find a hash with a prefix of four zeros. It demonstrates the use of Rust for cryptographic hashing and provides a simple interface for users to interact with the hashing functionality.

## Project Structure

```
pow-hash-cli
├── src
│   ├── main.rs       # Entry point of the application
│   └── lib.rs        # Contains the hashing logic
├── Cargo.toml        # Project configuration file
└── README.md         # Documentation for the project
```

## Getting Started

### Prerequisites

Make sure you have Rust installed on your machine. You can install Rust using [rustup](https://rustup.rs/).

### Building the Project

To build the project, navigate to the project directory and run:

```
cargo build
```

### Running the Application

To run the application, use the following command:

```
cargo run
```

This will execute the main function in `src/main.rs`, which will call the hashing function to find a hash with the specified prefix.

## Functionality

The core functionality of the application is implemented in `src/lib.rs`, where the `calculate_hash_with_prefix` function performs the hashing in a loop. It utilizes the SHA-256 hashing algorithm to compute the hash values.

## License

This project is licensed under the MIT License. See the LICENSE file for more details.