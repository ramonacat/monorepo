{
  inputs,
  pkgs,
  package-versions,
  ...
}:
pkgs.mkShell {
  packages =
    with pkgs;
    let
      prepare-kube-config = cluster: ''
        export KUBECONFIG=$(mktemp)
        chown $(id -u):$(id -g) $KUBECONFIG
        cleanup() { rm $KUBECONFIG; }
        trap cleanup EXIT

        pushd "$RAMONA_FLAKE_ROOT/secrets/" >/dev/null
        agenix -d ${cluster}-kubeconfig.age >$KUBECONFIG
        popd >/dev/null

        export KUBE_CONFIG_PATH="$KUBECONFIG"
      '';
    in
    [
      (stdenvNoCC.mkDerivation {
        name = "generate-syncthing-keys";
        src = ../scripts;
        nativeBuildInputs = [ makeWrapper ];
        installPhase = ''
          mkdir -p $out/bin/;

          cp generate-syncthing-keys.bash $out/bin/generate-syncthing-keys

          wrapProgram $out/bin/generate-syncthing-keys \
              --prefix PATH : "${
                lib.makeBinPath [
                  jq
                  syncthing
                  xidel
                  inputs.agenix.packages."${pkgs.stdenv.hostPlatform.system}".default
                ]
              }"
        '';
      })

      (stdenvNoCC.mkDerivation {
        name = "make-preinstall-bundle";
        src = ../scripts;
        nativeBuildInputs = [ makeWrapper ];
        installPhase = ''
          mkdir -p $out/bin/;

          cp make-preinstall-bundle.bash $out/bin/make-preinstall-bundle

          wrapProgram $out/bin/make-preinstall-bundle \
              --prefix PATH : "${lib.makeBinPath [ jq ]}"
        '';
      })

      (stdenvNoCC.mkDerivation {
        name = "generate-host-keys";
        src = ../scripts;
        nativeBuildInputs = [ makeWrapper ];
        installPhase = ''
          mkdir -p $out/bin/;

          cp generate-host-keys.bash $out/bin/generate-host-keys

          wrapProgram $out/bin/generate-host-keys \
              --prefix PATH : "${lib.makeBinPath [ ]}"
        '';
      })

      (pkgs.writeShellScriptBin "terraform" ''
        set -e

        pushd "$RAMONA_FLAKE_ROOT/secrets/" >/dev/null
        set -a
        eval "$(agenix -d terraform-tokens.age)" >/dev/null
        set +a
        popd >/dev/null

        ${prepare-kube-config "darkmore"}

        ${pkgs.terraform}/bin/terraform "$@"
      '')

      (pkgs.writeShellScriptBin "kubectl" ''
        set -e

        ${prepare-kube-config "darkmore"}
        ${pkgs.kubernetes}/bin/kubectl "$@"
      '')

      (pkgs.writeShellScriptBin "kubectl-christanti" ''
        set -e

        ${prepare-kube-config "christanti"}
        ${pkgs.kubernetes}/bin/kubectl "$@"
      '')

      (pkgs.writeShellScriptBin "argocd" ''
        set -e

        ${prepare-kube-config "darkmore"}
        ${pkgs.argocd}/bin/argocd "$@"
      '')

      (pkgs.writeShellScriptBin "velero" ''
        set -e

        ${prepare-kube-config "darkmore"}
        ${pkgs.velero}/bin/velero "$@"
      '')

      (pkgs.writeShellScriptBin "kubeseal" ''
        set -e

        ${prepare-kube-config "darkmore"}
        ${pkgs.kubeseal}/bin/kubeseal --controller-name sealed-secrets --controller-namespace sealed-secrets "$@"
      '')

      (pkgs.writeShellScriptBin "helm" ''
        set -e

        ${prepare-kube-config "darkmore"}
        ${pkgs.kubernetes-helm}/bin/helm "$@"
      '')

      (pkgs.writeShellScriptBin "kubetail" ''
        set -e

        ${prepare-kube-config "darkmore"}
        ${pkgs.kubetail}/bin/kubetail "$@"
      '')

      inputs.agenix.packages."${pkgs.stdenv.hostPlatform.system}".default

      age
      argocd
      rustPlatform.bindgenHook
      attic-client
      backblaze-b2
      deadnix
      kubeconform
      kubectl-cnpg
      minikube
      openssl_4_1.dev
      pkg-config
      postgresql_18
      postgresql_18.dev
      python3Packages.python
      python3Packages.uv
      shellcheck
      shfmt
      skopeo
      sqlx-cli
      statix
      tflint
      vault
      woodpecker-cli
      nix-fast-build
      nix-eval-jobs
      cargo-udeps
      go
      golangci-lint

      package-versions.nodejs
      package-versions.rust-version
    ];
  RAMONA_FLAKE_ROOT = ./..;
  VAULT_CAPATH = ../certificates;
  VAULT_ADDR = "https://vault.internal.ramona.fun";
}
