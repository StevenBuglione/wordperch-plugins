{ pkgs, cli, archive, sources, selected ? null, lockOnly ? false }:
pkgs.stdenv.mkDerivation {
  name = if lockOnly then "wordperch-plugin-lock" else "wordperch-plugins";
  src = sources;
  nativeBuildInputs = [ pkgs.rustc pkgs.cargo pkgs.clippy pkgs.rustfmt pkgs.python3 cli ];
  CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER = "${pkgs.lld}/bin/wasm-ld";
  pick = if selected == null then "" else selected;
  buildPhase = ''
    export HOME="$NIX_BUILD_TOP/isolated"
    export CARGO_HOME="$HOME/cargo"
    export CARGO_TARGET_DIR="$NIX_BUILD_TOP/target"
    mkdir -p "$HOME" "$out"
    tar -xzf ${archive} ./.cargo ./vendor ./sdk ./wit
    mv vendor "$NIX_BUILD_TOP/cargo-vendor-dir"
    sed -i "s|= \"vendor\"|= \"$NIX_BUILD_TOP/cargo-vendor-dir\"|" .cargo/config.toml
    if [ -n "$pick" ]; then
      python3 tools/build-collection --only "$pick" "$out"
    else
      python3 tools/build-collection ${pkgs.lib.optionalString lockOnly "--lock"} "$out"
    fi
  '';
  dontInstall = true;
  dontFixup = true;
}
