{
  description = "dead-simple stupid file encryption";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    naersk.url = "github:nix-community/naersk";
  };

  outputs =
    inputs:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];

      forSystem =
        system:
        let
          pkgs = inputs.nixpkgs.legacyPackages.${system};
          naerskLib = pkgs.callPackage inputs.naersk { };
        in
        {
          packages.default = naerskLib.buildPackage {
            src = ./.;
            CARGO_BUILD_TYPE = "release";
          };
          apps.default = {
            type = "app";
            program = "${inputs.self.packages.${system}.default}/bin/cup";
          };
        };
    in
    {
      packages = builtins.listToAttrs (
        map (system: {
          name = system;
          value = (forSystem system).packages;
        }) systems
      );

      apps = builtins.listToAttrs (
        map (system: {
          name = system;
          value = (forSystem system).apps;
        }) systems
      );
    };
}
