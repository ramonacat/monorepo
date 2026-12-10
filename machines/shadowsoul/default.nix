_: {
  imports = [
    ../../roles/all
    ../../roles/installed
    ../../roles/private
    ../../roles/server-private

    ./hardware.nix
    ./networking.nix
    ./snmpd.nix
    ./transmission.nix
  ];
  config = {
    ramona = {
      machine.location = "pl1";
      machine.zone = "pl1";
    };
  };
}
