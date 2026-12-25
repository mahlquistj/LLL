{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs = {
        nixpkgs.follows = "nixpkgs";
      };
    };
  };

  outputs = {
    self,
    nixpkgs,
    flake-utils,
    rust-overlay,
    # bevy-cli,
    ...
  }:
    flake-utils.lib.eachDefaultSystem
    (
      system: let
        overlays = [(import rust-overlay)];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        libs = with pkgs; [
          udev
          alsa-lib
          vulkan-loader
          libX11
          libXrandr
          libXcursor
          libXi
          libxkbcommon
          wayland
        ];
        libPath = pkgs.lib.makeLibraryPath libs;
        rustToolchain = pkgs.pkgsBuildHost.rust-bin.default;
      in
        with pkgs; {
          devShells.default = mkShell {
            RUST_SRC_PATH = "${rust.packages.stable.rustPlatform.rustLibSrc}";
            LD_LIBRARY_PATH = libPath;

            buildInputs = [rustToolchain];
            packages =
              [
                bacon
                cargo-nextest
                cargo-generate
                cargo-expand
                just
                pkg-config
                lld
                clang
              ]
              ++ libs;
          };
        }
    );
}
