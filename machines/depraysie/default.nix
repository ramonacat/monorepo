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
      machine.location = "home";
      machine.zone = "home";

      home-subnet = "10.64.0.0/28";

      kubernetes = {
        ip = "10.64.0.10";
        is-control-plane = false;
        host-pod-cidr = "10.65.0.0/24";
      };
    };
  };
}
