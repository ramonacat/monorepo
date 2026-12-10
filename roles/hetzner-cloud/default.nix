{ modulesPath, ... }: {
  imports = [
    (modulesPath + "/profiles/qemu-guest.nix")

    ./disko.nix
    ./hardware.nix
  ];
  config = {
    ramona.machine = {
      roles = [ "hetzner-cloud" ];
      location = "hetzner";
      zone = "hetzner";
    };
  };
}
