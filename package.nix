{
  lib,
  rustPlatform,
  nodejs-slim,
  fetchPnpmDeps,
  pnpm,
  pnpmConfigHook,
  wasm-pack,
  wasm-bindgen-cli_0_2_130,
  binaryen,
}:
rustPlatform.buildRustPackage (finalAttrs: let
  cargoToml = lib.importTOML "${finalAttrs.src}/Cargo.toml";
in {
  pname = cargoToml.package.name;
  inherit (cargoToml.package) version;

  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [./src ./Cargo.toml ./Cargo.lock ./index.html ./index.ts ./package.json ./pnpm-lock.yaml ./pnpm-workspace.yaml ./uno.config.ts ./vite.config.ts];
  };

  cargoLock.lockFile = "${finalAttrs.src}/Cargo.lock";
  pnpmDeps = fetchPnpmDeps {
    inherit (finalAttrs) pname version src;
    fetcherVersion = 5;
    hash = "sha256-jp8z88TJDWldyyhcuvHQRtgEuRgY0bJY8Tn1Mvm8PAw=";
  };

  nativeBuildInputs = [nodejs-slim pnpm pnpmConfigHook wasm-pack wasm-bindgen-cli_0_2_130 binaryen];

  buildPhase = ''
    runHook preBuild

    pnpm run build

    runHook postBuild
  '';

  dontCargoInstall = true;

  installPhase = ''
    runHook preInstall

    mkdir -p $out
    cp -r ./dist/* -t $out

    runHook postInstall      
  '';
})
