_: {
  imports = [
    ../../roles/private
    ../../roles/server-private

    ../../modules/kubernetes-christanti

    ./hardware.nix
    ./networking.nix
  ];
  config = {
    ramona = {
      machine.location = "pl1";
      machine.zone = "pl1";
      home-subnet = "10.64.0.16/32";

      kubernetes = {
        ip = "10.64.0.16";
        is-control-plane = true;
        host-pod-cidr = "10.65.1.0/24";
      };
    };
    services.etcd.initialClusterState = "existing";
  };
}
