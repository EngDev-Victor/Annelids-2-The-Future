# Annelids 2: Future

Remake/reboot planejado do **Annelids (cz.gdmt.AnnelidsDemo v1.122.4)** com foco em:
- **Desempenho** (Rust nativo)
- **Segurança** (memory safety do Rust)
- **Escalabilidade** (ECS + conteúdo data-driven)

## Stack escolhida
- **Linguagem:** Rust
- **Engine:** Bevy (camada de app/render/input)
- **Simulação:** crate `game_core` desacoplada (sem render), com fixed timestep
- **Dados:** armas/modos/mapas em formato data-driven (RON/JSON)
- **Ferramentas:** `tools_apak` para extração/conversão de assets do jogo original

## Estrutura do workspace
- `crates/game_core` — simulação (terreno destrutível, worms, projéteis, explosões)
- `crates/game_content` — definições de conteúdo (armas/modos)
- `crates/game_app` — app Bevy (scaffold)
- `crates/tools_apak` — inspetor/extrator do formato APAK (WIP)

## Status atual (base criada)
- Workspace Rust criado
- `game_core` compila e tem testes de fumaça (`cargo test -p game_core`)
- Protótipo de simulação implementado:
  - terreno bitmap destrutível (`carve_circle`)
  - worms (vida, mira, movimento básico, gravidade)
  - projéteis balísticos + bounce/fuse
  - explosão com dano em área e knockback
- `game_app` (Bevy) com protótipo jogável inicial (desktop): terreno simples, 2 worms, hotseat local por Tab, tiro
- `tools_apak` com comandos: `info`, `carve`, `strings`, `maps-index`
- Workflows GitHub Actions: `ci.yml`, `desktop.yml`, `android-apk.yml` (template)

## Controles (protótipo desktop)
- `A/D` ou `←/→`: mover
- `W/S` ou `↑/↓`: mirar
- `F` ou `Enter`: atirar
- `Space`: pular
- `Tab`: alternar worm (hotseat local)

## Achados da engenharia reversa (APK original)
- Pacote: `cz.gdmt.AnnelidsDemo` 1.122.4 (XAPK com splits)
- Núcleo do jogo: `lib/arm64-v8a/libannelids.so` (engine nativa C/C++)
- UI: RmlUi (`.rml`, shaders `rocket_ui_*`)
- Assets empacotados: `assets/core.pak`, `assets/maps.pak`, `assets/rui.pak` (magic `APAK`)
- Proteção: `libpairipcore.so` (Google PairIP)
- Mapas identificados: Crossroads, Fortresses, Corridors, Christmas, Flat world, Cliffs, Slopes, Igloos
- Modos identificados (strings): Deathmatch, Team Deathmatch, Capture the Flag, Conquest/Flags, Egg Hunt, King of the Hill, Missions

## Assets extraídos nesta sessão
- Sons: `../extracted/sounds/` (49 arquivos `.ogg`)
- Imagens extraídas dos PAKs (carving): `../extracted/pak_carved/core/` (56 `.webp`), `../extracted/pak_carved/maps/` (8 `.webp`)
- Inventário de strings: `../extracted/strings_inventory.json`

## Próximos passos recomendados
1. Finalizar o parser do formato `APAK` (tabela de entradas/nomeação de arquivos)
2. Converter assets originais para um pacote de conteúdo do remake
3. Implementar loop jogável no Bevy (render do terreno + worm + tiro)
4. Implementar física de terreno mais fiel (subida de rampa, escorregamento, água)
5. Adicionar arsenal data-driven (MVP: bazooka, granada, shotgun, dinamite, mina)
6. Portar modos/mapas do original

## Observação de ambiente
O ambiente ficou sem espaço em disco durante builds (`target/` grande). O diretório `target/` foi limpo após validação do `game_core`. Para compilar novamente:
```bash
/root/.cargo/bin/cargo check -p game_core
/root/.cargo/bin/cargo build -p tools_apak
```
