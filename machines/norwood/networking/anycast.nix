_: {
  config =
    let
      private-key-path = "/var/ramona/secrets/wireguard-route64/anycast-private-key";
    in
    {
      ramona.vault-agent.templates = [
        {
          contents = ''
            {{- with secret "secrets/hosts/norwood/wireguard-route64-anycast" -}}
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
                PublicKey = "Gco5CyWtcoyTL1l6AQxfuq5VT9OQHAlktSa63G2Awg4=";
                AllowedIPs = "0.0.0.0/0";
                Endpoint = "45.153.82.87:20190";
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
