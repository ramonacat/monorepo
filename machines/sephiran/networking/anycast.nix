_: {
  config =
    let
      private-key-path = "/var/ramona/secrets/wireguard-route64/anycast-private-key";
    in
    {
      ramona.vault-agent.templates = [
        {
          contents = ''
            {{- with secret "secrets/hosts/sephiran/wireguard-route64-anycast" -}}
                {{- .Data.data.private_key -}}
            {{- end -}}
          '';
          destination = private-key-path;
        }
      ];
      systemd.network = {
        netdevs = {
          "05-anycast-route64" = {
            netdevConfig = {
              Kind = "wireguard";
              Name = "route64-anycast";
            };
            wireguardConfig = {
              PrivateKeyFile = private-key-path;
              RouteTable = "off";
            };
            wireguardPeers = [
              {
                PublicKey = "IjKQ77Jhd+cAOFrZBwYAftSJ1J1ka3gAeIskG9y5HXg=";
                AllowedIPs = "0.0.0.0/0";
                Endpoint = "185.10.17.182:20070";
                PersistentKeepalive = 15;
              }
            ];
          };
        };
        networks = {
          "05-anycast-route64" = {
            matchConfig = {
              Name = "route64-anycast";
            };
            linkConfig = {
              ActivationPolicy = "always-up";
            };
            addresses = [
              {
                Address = "192.208.1.165/31";
                AddPrefixRoute = false;
              }
            ];
            routes = [
              {
                Gateway = "192.208.1.164";
                GatewayOnLink = true;
                Destination = "0.0.0.0/0";
                Table = 100;
              }
            ];
            routingPolicyRules = [
              {
                From = "192.208.1.165/31";
                Table = 100;
              }
            ];
          };
        };
      };
    };
}
