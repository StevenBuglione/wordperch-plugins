{
  description = "Independently built WordPerch plugins";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/1c89083e451e891152365b799595cf7790a43325";
  outputs = { nixpkgs, ... }:
    let
      each = f: nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-linux" ]
        (system: f nixpkgs.legacyPackages.${system});
      kit = builtins.fromTOML (builtins.readFile ./sdk.lock);
      archive = pkgs: pkgs.requireFile {
        name = "wordperch-plugin-sdk-${kit.version}.tar.gz";
        sha256 = kit.archive_sha256;
        message = "Import the pinned archive with tools/sdk first.";
        meta.license = pkgs.lib.licenses.mit;
      };
      compile = pkgs: pkgs.stdenv.mkDerivation {
        name = "wordperch-plugin-cli-${kit.version}";
        src = archive pkgs;
        sourceRoot = ".";
        nativeBuildInputs = [ pkgs.rustc pkgs.cargo pkgs.lld ];
        buildPhase = ''
          sha256sum --quiet -c SHA256SUMS
          head -n "$(wc -l < sdk.toml)" ${./sdk.lock} | cmp - sdk.toml
          test "$(rustc --version)" = '${kit.rustc}'
          test "$(cargo --version)" = '${kit.cargo}'
          test "$(wasm-ld --version)" = '${kit.linker}'
          export CARGO_HOME="$NIX_BUILD_TOP/cargo"
          cargo build --offline --locked --manifest-path sdk/cli/Cargo.toml
        '';
        installPhase = ''
          install -Dm755 sdk/cli/target/debug/wordperch-plugin "$out/bin/wordperch-plugin"
        '';
      };
      sources = pkgs: pkgs.lib.fileset.toSource {
        root = ./.;
        fileset = pkgs.lib.fileset.unions [
          ./Cargo.toml ./Cargo.lock ./clippy.toml ./rustfmt.toml ./build-folders.toml ./repository.json
          ./plugins ./shelf.toml ./policy/blocked.json ./tools/build-collection ./tools/shelf
        ];
      };
      validate = pkgs: pkgs.runCommandLocal "wordperch-plugin-manifests" {
        nativeBuildInputs = [ (compile pkgs) ];
      } ''
        tar -xzf ${archive pkgs} ./sdk.toml ./SHA256SUMS
        wordperch-plugin repo init review
        cp ${./repository.json} review/repository.json
        cp -r ${./plugins}/. review/plugins/
        cd review
        wordperch-plugin repo validate > "$out"
      '';
      collection = pkgs: args: import ./collection.nix ({
        inherit pkgs;
        archive = archive pkgs;
        cli = compile pkgs;
        sources = sources pkgs;
      } // args);
      shelf = pkgs: pkgs.runCommandLocal "wordperch-offline-shelf" {
        nativeBuildInputs = [ pkgs.python3 ];
      } ''
        cat ${validate pkgs}
        cd ${sources pkgs}
        python3 tools/shelf ${collection pkgs {}} "$out"
      '';
      sample = pkgs: pkgs.stdenv.mkDerivation {
        name = "wordperch-community-sample";
        src = archive pkgs;
        sourceRoot = ".";
        nativeBuildInputs = [ pkgs.rustc pkgs.cargo (compile pkgs) ];
        CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER = "${pkgs.lld}/bin/wasm-ld";
        buildPhase = ''
          export CARGO_HOME="$NIX_BUILD_TOP/cargo"
          export CARGO_TARGET_DIR="$PWD/target"
          wordperch-plugin new provider sample-provider --sdk "$PWD/sdk"
          cd sample-provider
          sed -i 's/"author": ""/"author": "Sample publisher"/' plugin.json
          wordperch-plugin test --offline
          wordperch-plugin check "$CARGO_TARGET_DIR/wordperch/sample-provider.wasm"
        '';
        installPhase = ''
          install -Dm644 "$CARGO_TARGET_DIR/wordperch/sample-provider.wasm" "$out/sample-provider.wasm"
        '';
      };
      withSources = builtins.pathExists ./build-folders.toml;
      folders = if withSources then (builtins.fromTOML (builtins.readFile ./build-folders.toml)).plugins else {};
    in {
      packages = each (pkgs: {
        cli = compile pkgs;
        sample = sample pkgs;
      } // pkgs.lib.optionalAttrs withSources {
        collection = collection pkgs {};
        validate = validate pkgs;
        shelf = shelf pkgs;
        lock = collection pkgs { lockOnly = true; };
      } // pkgs.lib.mapAttrs' (id: _: pkgs.lib.nameValuePair "plugin-${id}"
        (collection pkgs { selected = id; })) folders);
      checks = each (pkgs: { community = sample pkgs; } // pkgs.lib.optionalAttrs withSources {
        packages = collection pkgs {};
        validate = validate pkgs;
        shelf = shelf pkgs;
      });
    };
}
