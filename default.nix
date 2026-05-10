let
  sources = import ./npins { };
  system = "x86_64-linux";
  pkgs = import sources.nixpkgs {
    inherit system;
    overlays = [ (import sources.rust-overlay) ];
  };
in
{
  shell = pkgs.mkShell {
    buildInputs = [
      pkgs.rust-bin.stable.latest.default
      pkgs.probe-rs-tools
      pkgs.rust-analyzer
    ];
  };
}
