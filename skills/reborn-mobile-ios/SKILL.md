---
name: reborn-mobile-ios
description: "Estado do iOS/IPA do Reborn 338. Tudo abaixo foi conferido nas fontes em 06/12/2026."
---

# Mobile iOS (IPA) — Reborn 338

Estado do iOS/IPA do Reborn 338. Tudo abaixo foi conferido nas fontes em 06/12/2026.

## O repo indicado pelo dono — `tocolo/iOpenRB-338`: 404

- Verificado com `gh repo view tocolo/iOpenRB-338` em 06/12/2026: **não existe** — `GraphQL: Could not resolve to a Repository with the name 'tocolo/iOpenRB-338'`.
- Era 404 em 05/12/2026 e **continua 404 em 06/12/2026**. Não há código, workflow, release ou artefato para referenciar. Não inventar que existe código dele.

## O que existe de iOS no nosso repo: nada

- Conferido em 06/12/2026 (busca por `ios`, `ipa`, `xcode`, `WKWebView`, `aarch64-apple-ios` em `.github/workflows/`, `scripts/`, `android/`, `.cargo/`, `Cargo.toml`): **nenhum target iOS, nenhum projeto Xcode, nenhum pipeline de IPA**.
- Os únicos acertos foram falsos positivos: `asiosdk` (o SDK do ASIO, Windows) contém "ios", e `release.yml` cita `pkgbuild/productbuild (Xcode)` para o **`.pkg` do macOS desktop** — que não é iOS e não serve como IPA.
- O `release.yml` builda 6 targets — Linux x64/arm64, Windows x64/arm64, macOS x64/arm64 — e nenhum deles é iOS. O `.dmg` e o `.pkg` são macOS desktop.

## O que falta para existir um IPA (gap, a criar — nada disto existe)

1. **Código — a casca iOS.** Não existe nenhum app iOS. O caminho mais curto, espelhando o Android v1 (`reborn-mobile-android`), seria uma casca com `WKWebView` em tela cheia carregando o app web publicado (`https://esaaraujo-lab.github.io/Reborn-338/web/?skin=modern`), com a tela de fallback quando o carregamento falha. A alternativa (motor Rust nativo via FFI, como o repo do Kyoaikun faz no Android) não tem nenhum código nem referência para iOS.
2. **Build — projeto Xcode + pipeline.** Não existe projeto Xcode nem workflow que builde iOS. Falta criar o projeto e um pipeline (runner `macos-*` no GitHub Actions, ou Xcode local) que compile a casca e gere o `.ipa`.
3. **Assinatura.** Não existe certificado, provisioning profile, bundle id nem conta Apple Developer registrada para o app. Um IPA instalável precisa de assinatura válida — sem isso só existe build não-assinado, que não instala num iPhone comum.
4. **Distribuição.** Nada definido: TestFlight/App Store, distribuição ad-hoc ou sideload — nenhuma das rotas foi escolhida, e não há conta nem perfil para nenhuma delas.
5. **Validação.** Nenhum teste em iPhone real foi feito (nem poderia: não há IPA). O equivalente ao que falta validar no Android — instalar e abrir no aparelho do dono — também está pendente aqui, um passo antes: primeiro precisa existir o IPA.

## Regra

- **Não afirmar que existe app iOS, IPA, build ou repo.** Qualquer pedido de "o IPA" volta com este gap: o repo indicado está 404 desde 05/12, e o trabalho (casca + build + assinatura + distribuição + validação) ainda não começou. Se o dono indicar outro repo ou decidir a rota (WebView ou motor nativo), re-verificar o repo com `gh repo view` antes de escrever qualquer coisa sobre ele.

## Procedimento diante de pedido de iOS/IPA

1. Responder com o gap acima: sem repo (404), sem casca, sem build, sem assinatura, sem distribuição, sem teste.
2. Se o dono indicar outro repo/rota, verificar com `gh repo view` antes de escrever qualquer afirmação.
3. Só começar (casca espelhando `reborn-mobile-android`, pipeline, assinatura) com decisão dele sobre rota e distribuição.

## Relacionadas

- `reborn-mobile-android` — APK nosso.
- `reborn-deploy` — builds.
- `openrb-orb-acid` — repos iOS citados.
