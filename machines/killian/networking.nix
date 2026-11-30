{ config, ... }: {
  networking.hostName = "killian";

  systemd.network = {
    netdevs = {
      "05-dummy0-k8s-ip".netdevConfig = {
        Kind = "dummy";
        Name = "dummy0-k8s-ip";
      };
    };
    networks = {
      "05-dummy0-k8s-ip" = {
        matchConfig = {
          Name = "dummy0-k8s-ip";
        };
        networkConfig = {
          Address = "${config.ramona.kubernetes.ip}/32";
        };
        linkConfig = {
          ActivationPolicy = "always-up";
        };
      };
      "05-enp1s0" = {
        enable = true;
        matchConfig = {
          Name = "enp1s0";
        };
        DHCP = "yes";

        networkConfig = {
          IPv6PrivacyExtensions = "kernel";
          DNSDefaultRoute = false;
        };
      };
    };
  };

  ramona = {
    router = {
      enabled = true;
      interfaces = [
        {
          name_pattern = "dummy0-k8s-ip";
          cost = 1;
          kind = "Passive";
        }
      ];
    };
    wireguard = {
      enabled = true;
      host = "d.rumanowski.com";
      available_ports = [
        49153
        49155
      ];
    };
  };
}
