{
  description = "gRPC Greeter Example with Go and Rust";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        rustToolchain = pkgs.rust-bin.stable.latest.default;
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            # Buf for protobuf management
            buf

            # Go
            go

            # Rust (latest stable)
            rustToolchain

            # Protobuf
            protobuf

            # Useful tools
            grpcurl
          ];

          shellHook = ''
            echo "gRPC Greeter development environment"
            echo "Available tools: buf, go, cargo, protoc, grpcurl"
          '';
        };
      }
    );
}
