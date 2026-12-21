{
  description = "rice-ui: declarative UI library for Wayland shells";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    { nixpkgs, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        # Native libraries needed at build time (pkg-config) and run time (dlopen).
        libs = with pkgs; [
          wayland
          libxkbcommon
          fontconfig
          freetype
          # GPU backends (wgpu)
          vulkan-loader
          libGL
        ];
      in
      {
        devShells.default = pkgs.mkShell {
          packages = [ pkgs.pkg-config ];
          buildInputs = libs;
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath libs;
        };
      }
    );
}
