{
  pkgs,
  config,
  lib,
  ...
}:
{
  systemd.services.kube-proxy = {
    description = "kubernetes proxy";
    wantedBy = [ "kubernetes.target" ];
    after = [ "network.target" ];
    unitConfig = {
      StartLimitIntervalSec = 5;
    };
    path = with pkgs; [
      iptables
      nftables
      conntrack-tools
    ];
    serviceConfig =
      let
        klib = import ./_lib.nix { inherit lib config; };
        kube-proxy-config = pkgs.writeText "kube-proxy.conf" ''
          apiVersion: kubeproxy.config.k8s.io/v1alpha1
          bindAddress: ${config.ramona.kubernetes.ip}
          bindAddressHardFail: false
          clientConnection:
            kubeconfig: ${klib.kubeconfig-path "default-kube-proxy"}
          clusterCIDR: ${config.ramona.kubernetes.pod-cidr}
          kind: KubeProxyConfiguration
          logging:
            format: 'json'
          metricsBindAddress: "0.0.0.0:10249"
          mode: nftables
          nftables:
            masqueradeAll: false
          nodePortAddresses:
            - primary
            - 10.254.0.0/16
        '';
      in
      {
        RestartSec = "10s";
        Restart = "on-failure";
        CPUSchedulingPolicy = "rr";
        CPUSchedulingPriority = 49;
        IOSchedulingPriority = 1;
        Nice = -10;
        ExecStart = ''
          ${pkgs.kubernetes}/bin/kube-proxy \
              --config=${kube-proxy-config} \
              --hostname-override=${config.networking.hostName}
        '';
      };
  };
}
