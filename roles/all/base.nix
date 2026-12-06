{ pkgs, ... }: {
  config = {
    security.sudo.wheelNeedsPassword = true;
    users.mutableUsers = false;
    boot.initrd.systemd.emergencyAccess = true;

    environment.systemPackages = with pkgs; [
      atop
      htop
      iotop
      iftop
      neovim
      perf
      sysstat
      conntrack-tools
      tshark
      net-tools
      dig

      ramona.r
    ];

    system.stateVersion = "22.11";
    zramSwap.enable = true;
    nix.package = pkgs.lixPackageSets.stable.lix;
  };
}
