# kitty — Roadmap de Fases

## Fase 1 — MVP [em andamento]

Editor básico de terminal.

- [x] Abrir arquivo via argumento CLI
- [x] Editar texto (inserir, deletar, nova linha)
- [x] Salvar arquivo (Ctrl+S)
- [x] Navegar com setas
- [x] Suporte UTF-8
- [x] Barra de status (linha/coluna)
- [x] Barra de título (nome do arquivo)

## Fase 2 — Explorer [ ]

Painel lateral de arquivos.

- [ ] Abrir pasta como workspace
- [ ] Navegação por árvore de arquivos
- [ ] Busca de arquivos
- [ ] Troca de arquivos abertos
- [ ] Layout split: explorer | editor

## Fase 3 — Command Palette [ ]

Paleta de comandos estilo VS Code (Ctrl+P).

- [ ] Modal pesquisável
- [ ] Comandos: open file, save file, rename file, search text
- [ ] Sistema básico de configuração (~/.config/kitty/)

## Fase 4 — Sistema de Comandos [ ]

API interna de comandos.

```rust
trait Command {
    fn execute(&self, ctx: &mut Context);
}
```

- [ ] Trait `Command` + `Context`
- [ ] Registro de comandos: save_file, open_file, rename_file, close_file
- [ ] Toda ação do editor passa por esse sistema

## Fase 5 — Plugins [ ]

Sistema de plugins via JavaScript.

- [ ] Diretório `~/.kitty/plugins/`
- [ ] Formato: `plugin.toml` + `script.js`
- [ ] Runtime JS (Deno Core ou QuickJS)
- [ ] API: `registerCommand(name, fn)`
- [ ] Acesso ao editor: `editor.insert(text)`

## Fase 6 — LSP [ ]

Language Server Protocol.

- [ ] Cliente LSP genérico
- [ ] Suporte: Python, TypeScript, Rust
- [ ] Autocomplete
- [ ] Hover
- [ ] Go to definition
- [ ] Diagnósticos (erros/warnings inline)

## Fase 7 — Terminal Integrado [ ]

Terminal embutido no editor.

- [ ] Layout: explorer | editor / terminal
- [ ] Rodar comandos sem sair do editor
- [ ] Múltiplos terminais

## Fase 8 — Git [ ]

Integração com Git.

- [ ] Status na barra inferior (branch, +/-/~)
- [ ] Diff inline
- [ ] Commit via comando

## Fase 9 — IA [ ]

Integração com provedores de IA.

```rust
trait AiProvider {
    fn complete(&self, ctx: &CompletionContext) -> String;
    fn explain(&self, code: &str) -> String;
}
```

- [ ] Provedores: OpenAI, Anthropic, Ollama, OpenRouter
- [ ] Autocomplete com IA
- [ ] Explicação de código
