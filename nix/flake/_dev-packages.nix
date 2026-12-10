pkgs:
with pkgs; [
    qt6.qtshadertools # qsb: the kit's shaders
    dbus # tools/keyring-test
    socat
    xvfb # tools/accounts-probe renders under a private Xvfb
]
