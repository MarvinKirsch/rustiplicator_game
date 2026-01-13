{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  buildInputs = with pkgs; [
    pkg-config
    wayland
    libxkbcommon
    alsa-lib
    udev
    vulkan-loader
  ];

  LD_LIBRARY_PATH = with pkgs; lib.makeLibraryPath [
    wayland
    libxkbcommon
    vulkan-loader
    alsa-lib
  ];
}
