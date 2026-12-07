# Contribuindo com o ACVC

[English](CONTRIBUTING.md)

**Júlio Fábio Chagas ([`samuraisatoshi`](https://github.com/samuraisatoshi))** mantém o ACVC.
As mudanças seguem um trem de releases inspirado no desenvolvimento do kernel Linux: `feat/*` e `fix/*` -> `next` -> `rc/vX.Y.Z` -> `main`.
Uma mudança pequena não gera release. Releases são planejadas e promovidas uma vez.

## 1. Topologia de branches

| Camada | Branch | Papel | Pull requests aceitos |
| :--- | :--- | :--- | :--- |
| **Tópico** | `feat/<área>-<tópico>`, `fix/<área>-<defeito>` | Branch curta para um card ou um defeito. | Para `next`, ou para `rc/vX.Y.Z` durante o congelamento. |
| **Integração** | `next` | Janela de merge contínua, como o linux-next. | Features validadas, refatorações, testes e ferramentas. |
| **Release candidate** | `rc/vX.Y.Z` | Congelamento de estabilização. | Correções de regressão com `Fixes: <sha>`, segurança e documentação. |
| **Mainline** | `main` | Só código lançado. | Um pull request de promoção (`rc/vX.Y.Z -> main`). |

A área é o crate (`domain`, `store`, `app`, `cli`, `tui`, `text`) ou `ci`, `docs`, `specs`, `release`.

Regras:

1. Rulesets bloqueiam push direto, force-push e exclusão em `main`, `next` e `rc/*`.
2. Não abra pull requests rotineiros contra `main`.
3. Todo pull request precisa da aprovação do code owner (`.github/CODEOWNERS`) e do check `clippy + test` verde.
4. Pull requests entram só por squash. A branch de tópico é apagada depois do merge.
5. Tags `vX.Y.Z` existem só em `main`, e só quando o mantenedor nomeia a versão. O workflow de release recusa tag cujo commit não está em `main`.
6. Release candidates são branches, não releases. Não publicam nada.

## 2. Trem de releases

1. **Janela de merge.** Tópicos entram em `next` quando o card cumpre seus critérios de aceite.
2. **Congelamento.** Quando os cards planejados da release estão em `next`, ajuste a versão do pacote para `X.Y.Z` em `next` e envie `next` para `rc/vX.Y.Z`.
3. **Estabilização.** Em `rc/vX.Y.Z` entram só correções: regressões (`Fixes: <sha>`), segurança e documentação. Nenhuma feature nova. Cada correção vai também para `next`.
4. **Promoção.** Quando o checklist da seção 5 passa, abra um pull request de `rc/vX.Y.Z` para `main` e faça o merge depois da aprovação do mantenedor.
5. **Release.** O mantenedor cria a tag `vX.Y.Z` em `main`. O workflow de release compila e publica os binários.

## 3. Regras de engenharia

1. Arquitetura hexagonal: o crate de domínio não depende de adaptadores; as interfaces de repositório ficam no domínio; a raiz de composição é a CLI.
2. Nenhum arquivo Rust passa de 540 linhas.
3. Comentários têm no máximo duas linhas. A explicação longa fica num documento referenciado pelo comentário.
4. Os valores de status no JSON continuam `on_frontier`, `superseded`, `rejected` e `unmeasured`.
5. Sem regressões: o teste da sessão documentada (`crates/cli/tests/golden_session.rs`) repete a sessão da documentação contra o transcript da 0.1.2. Corpos de erro só podem ganhar campos. Uma mudança de comportamento intencional regenera o transcript no mesmo pull request e explica o motivo.

## 4. Como contribuir

1. Crie `feat/<área>-<tópico>` ou `fix/<área>-<defeito>` a partir de `next` (de `rc/vX.Y.Z` para correção no congelamento).
2. Rode as verificações locais:

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

3. Rode o Snyk nos arquivos alterados. Corrija todo problema alto ou crítico.
4. Abra o pull request contra `next` (ou `rc/vX.Y.Z` com o trailer `Fixes: <sha>`) e preencha `.github/PULL_REQUEST_TEMPLATE.md`.

## 5. Checklist de promoção

- Todos os cards planejados para a release estão concluídos.
- O CI está verde em `rc/vX.Y.Z`.
- A sessão documentada roda nos binários Linux e macOS gerados do candidato.
- O Snyk está limpo no diff completo desde a release anterior.
- As notas em `.github/workflows/release.yml` descrevem a release.
- A versão do pacote é igual à tag.

## 6. Rulesets do repositório

Aplique ou atualize os rulesets quando a governança de branches mudar:

```sh
./.github/scripts/enable-branch-protection.sh
```

O script configura merge só por squash, ativa o reporte privado de vulnerabilidades e aplica as regras de pull request, CI e code owner em `main`, `next` e `rc/*`.
