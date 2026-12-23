#!/bin/sh
# Applique la règle udev du paquet sans attendre un redémarrage.
if command -v udevadm > /dev/null; then
  modprobe uinput || true
  udevadm control --reload || true
  udevadm trigger --action=change --subsystem-match=input --subsystem-match=misc || true
fi
exit 0
