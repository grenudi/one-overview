# discarded-archived-fruitless-chuanqisun-tryout: tried and found of no use for us; view only, do not change, fix or build on it
# The page built from the pinned copy of Continuous UI and our changes, where neither the network nor a home folder can be
# reached: only the packages its lock file names, each held to its checksum, and none of their install scripts run.
let
  pkgs = import (builtins.fetchTarball {
    url = "https://github.com/NixOS/nixpkgs/archive/cdaea047fcab9e534ffff5011e32872ec500665d.tar.gz";
    sha256 = "1rd6jj80i3n88mh6yrvaah60yx3pb0sf9bbd7sp7gnq0i4axgfys";
  }) { config = { }; overlays = [ ]; };
  handModel = pkgs.fetchurl {
    url = "https://storage.googleapis.com/mediapipe-models/hand_landmarker/hand_landmarker/float16/1/hand_landmarker.task";
    hash = "sha256-+8KjAIDDxVcJO13fwzRpgTLrNBBEzO4yLM+LzzYHzeE=";
  };
in
pkgs.buildNpmPackage {
  name = "one-overview-near";
  src = ./upstream;
  patches = [ ./ours.patch ];
  npmDepsHash = "sha256-cN+cbc46sxolnsdUSKElQPlRiKRjI01uWw1jXduDVi4=";
  npmFlags = [ "--ignore-scripts" ];
  installPhase = ''
    cp -r dist $out
    cp ${handModel} $out/mediapipe/hand_landmarker.task
    {
      cat ${./notices.txt} LICENSE
      for p in @fontsource-variable/space-grotesk @fontsource/ibm-plex-mono @fontsource-variable/material-symbols-rounded lit-html rxjs tslib; do
        printf "\n\n===== %s\n\n" "$p"
        cat node_modules/$p/LICENSE*
      done
    } > $out/licences.txt
  '';
}
