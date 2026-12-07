{
  inputs,
  local-packages,
  system,
}:
let
  overlays = [
    (import inputs.rust-overlay)
    (_: prev: {
      ramona = prev.lib.mapAttrs (_: v: v.package) local-packages.apps;
      agenix = inputs.agenix.packages."${system}".default;
      sqlx-cli = prev.sqlx-cli.overrideAttrs (prev-attrs: {
        buildInputs = prev-attrs.buildInputs ++ [ prev.sqlite ];
      });
      attic-server = prev.attic-server.overrideAttrs (prev-attrs: {
        patches = prev-attrs.patches ++ [
          (prev.fetchpatch2 {
            url = "https://github.com/buengese/attic/commit/509c795f71819d4158fd271230524ca35ab8d6af.diff";
            hash = "sha256-+Kdk+SwuTfOdQHjxlvrevd6eucHKtv+1Ihh/++I+aGI=";
          })
        ];

      });
    })
    (_: prev: {
      inherit (prev.lixPackageSets.stable)
        nixpkgs-review
        nix-eval-jobs
        colmena
        ;
    })
  ];
  pkgsConfig = {
    allowUnfree = true;
    android_sdk.accept_license = true;
  };
in
import inputs.nixpkgs {
  inherit overlays system;

  config = pkgsConfig // {
    packageOverrides = pkgs: {
      # Dark magic for transcoding acceleration on hallewell
      vaapiIntel = pkgs.vaapiIntel.override { enableHybridCodec = true; };
    };
  };
}
