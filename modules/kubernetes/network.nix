{
  config,
  lib,
  pkgs,
  ...
}:
{
  config = {
    systemd.services.containerd.path = with pkgs; [ nftables ];
    environment.etc =
      let
        config-path = "/cni/net.d";
      in
      {
        "${config-path}/10-bridge.conf".text = ''
          {
              "cniVersion": "0.2.0",
              "name": "mynet",
              "type": "bridge",
              "bridge": "cni0",
              "isGateway": true,
              "isDefaultGateway": true,
              "ipMasq": false,
              "ipMasqBackend": "nftables",
              "hairpinMode": true,
              "ipam": {
                  "type": "host-local",
                  "subnet": "${config.ramona.kubernetes.host-pod-cidr}",
                  "routes": [
                  ]
              }
          }
        '';
        "${config-path}/20-portmap.conf".text = ''
          {
              "cniVersion": "0.2.0",
              "name": "partmap",
              "type": "portmap",
              "capabilities": {"portMappings": true}
          }
        '';
        "${config-path}/99-loopback.conf".text = ''
          {
              "cniVersion": "0.2.0",
              "name": "lo",
              "type": "loopback"
          }
        '';
      };
    networking = {
      nftables.tables.masq-net = {
        family = "inet";
        content = ''
          chain postrouting { 
            type nat hook postrouting priority srcnat - 5; policy accept;

            ct state established,related accept
            ip saddr ${config.ramona.kubernetes.host-pod-cidr} ip daddr ${config.ramona.kubernetes.host-pod-cidr} return

            ip saddr != 10.0.0.0/8 ip daddr 10.0.0.0/8 snat to ${config.ramona.kubernetes.ip}
            # do not let nftables masquerade when using the main ip of the node, otherwise this can lead to confusion about the source ip in case of services, which don't have a real route
            ip saddr == ${config.ramona.kubernetes.ip} ip daddr 10.0.0.0/8 snat to ${config.ramona.kubernetes.ip}

            iifname cni0 ip daddr != 10.0.0.0/8 masquerade
          };
        '';
      };
      firewall = {
        trustedInterfaces = [
          "cni0"
        ];
        # TODO probably use more specific address ranges here
        extraInputRules = lib.mkIf config.ramona.kubernetes.is-control-plane ''
          ip saddr 10.0.0.0/8 tcp dport 6443 accept
          ip saddr 100.64.0.0/10 tcp dport 6443 accept
        '';
      };
    };

    ramona.router = {
      enabled = true;
    };
  };
}
