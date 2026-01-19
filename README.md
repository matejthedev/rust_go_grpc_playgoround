# gRPC Greeter Example: Go + Rust with Buf

A simple gRPC "greet" service implemented in both Go and Rust, demonstrating cross-language interoperability using [Buf](https://buf.build/) for protocol buffer management and code generation.

## Overview

This project contains:
- A shared protobuf definition for a `GreeterService`
- A Go implementation (server and client)
- A Rust implementation (server and client)

All four combinations work: Go↔Go, Rust↔Rust, Go→Rust, Rust→Go.

## Project Structure

```
.
├── buf.yaml              # Buf module configuration
├── buf.gen.yaml          # Buf code generation configuration
├── proto/
│   └── greeter/v1/
│       └── greeter.proto # Service definition
├── go-greeter/
│   ├── go.mod
│   ├── main.go
│   └── gen/              # Generated Go code
└── rust-greeter/
    ├── Cargo.toml
    ├── src/
    │   ├── lib.rs
    │   └── main.rs
    └── gen/              # Generated Rust code
```

## Prerequisites

This project uses Nix flakes with direnv for dependency management. Required tools are provided automatically:
- buf
- go
- cargo (Rust)
- protoc
- grpcurl

### Setup

```bash
# Allow direnv (one-time)
direnv allow

# Or manually enter the nix shell
nix develop
```

## Usage

### Generate Code

If you modify the proto file, regenerate the code:

```bash
buf lint      # Validate proto files
buf generate  # Generate Go and Rust code
```

### Build

```bash
# Go
cd go-greeter && go build

# Rust
cd rust-greeter && cargo build --release
```

### Run

#### Go

```bash
# Server
go run main.go -mode server

# Client
go run main.go -mode client -name Alice
```

Flags:
- `-mode`: `server` or `client` (default: `server`)
- `-addr`: Server address (default: `127.0.0.1:50051`)
- `-name`: Name to greet, client mode only (default: `World`)

#### Rust

```bash
# Server
cargo run --release -- server

# Client
cargo run --release -- client --name Bob
```

Options:
- `server --addr <ADDR>`: Start server (default: `0.0.0.0:50051`)
- `client --addr <ADDR> --name <NAME>`: Connect to server (default: `http://127.0.0.1:50051`)

### Test Cross-Language Communication

| Scenario | Server | Client |
|----------|--------|--------|
| Go ↔ Go | `cd go-greeter && go run main.go -mode server` | `cd go-greeter && go run main.go -mode client -name Alice` |
| Rust ↔ Rust | `cd rust-greeter && cargo run --release -- server` | `cd rust-greeter && cargo run --release -- client --name Bob` |
| Go server, Rust client | `cd go-greeter && go run main.go -mode server` | `cd rust-greeter && cargo run --release -- client --name Charlie` |
| Rust server, Go client | `cd rust-greeter && cargo run --release -- server` | `cd go-greeter && go run main.go -mode client -name David` |

### Expected Output

```
# Go server response
Response: Hello, Alice! (from Go server)

# Rust server response
Response: Hello, Bob! (from Rust server)
```

## Proto Definition

```protobuf
service GreeterService {
  rpc Greet(GreetRequest) returns (GreetResponse);
}

message GreetRequest {
  string name = 1;
}

message GreetResponse {
  string message = 1;
}
```

## Dependencies

### Go
- `google.golang.org/grpc`
- `google.golang.org/protobuf`

### Rust
- `tonic` - gRPC framework
- `prost` - Protocol Buffers
- `tokio` - Async runtime
- `clap` - CLI argument parsing
