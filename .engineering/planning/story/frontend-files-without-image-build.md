---
format: aep.planning-md/3
id: story:frontend-files-without-image-build
kind: story
status: implemented
title: A web bundle served without an image build
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T13:45:14Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T13:45:14Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T13:45:14Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:realization`: a frontend's web bundle reaches a Kubernetes target that has no image build provider, with no hand-written image definition.

## Context

- The runtime consumer's row R98 (2026-11-28, at 59129eb): a bundle of agenticspec cf83d9e holds a UI unit (kind service, role operator-ui, code `{kind: static, archive, digest}`, 458752 bytes) beside a server unit. `generate kubernetes` refuses the UI with `image_build_unprovided`: the web bundle is served from an image an `image_build` provider builds, and cloudspec runs no build. A local cluster that imports images and has no registry and no build provider leaves the consumer only a hand-written image definition.
- Both archives probed are under 1 MiB (458752 and 692736 bytes; the second is about 924 KiB once base64-encoded). A Kubernetes object holds at most 1 MiB.
- With a binding naming `image_build.provider` and `images.operator-ui` the UI already lowers to a Deployment, a Service, a NetworkPolicy and an Ingress.

## Acceptance

- A binding selects the lowering `frontend: {lowering: files}` with a static-file server image pinned by digest (`images.static_server: <ref>@sha256:<hex>`); cloudspec names no image of its own.
- With it, `generate kubernetes` writes the bundle's files into ConfigMaps (`binaryData`, split over several ConfigMaps of at most 1 MiB each, mounted as one projected volume) and a Deployment of the static-file server serving them; the archive digest is an annotation and the ConfigMap names carry a digest prefix so a new bundle rolls the Deployment.
- A bundle whose files exceed a stated total (`frontend_files_too_large`, naming the size and the bound) or that has no static server image (`static_server_unprovided`) is refused by name; without the binding the current `image_build_unprovided` refusal stays.
- The coverage says which lowering was written (`files` or `image`). A neutral fixture of about 700 KiB of files gives byte-stable goldens.
