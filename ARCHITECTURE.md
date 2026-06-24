# kitty — Arquitetura

## Visão geral

```
kitty-ide/
├── src/
│   ├── main.rs          # Entry point: setup terminal + event loop
│   ├── app.rs           # App struct: orquestra buffer + cursor + actions
│   ├── input.rs         # KeyEvent → AppAction (sem lógica de negócio)
│   ├── editor/
│   │   ├── mod.rs       # Re-exports públicos do módulo editor
│   │   ├── buffer.rs    # Armazenamento de linhas + I/O de arquivo
│   │   └── cursor.rs    # Posição (row, col) + regras de movimento
│   └── ui/
│       └── mod.rs       # Layout ratatui: render(frame, &app)
└── tests/
    ├── buffer_tests.rs  # Testes unitários do buffer
    └── cursor_tests.rs  # Testes unitários do cursor
```

## Fluxo de dados

```
Teclado
  → crossterm::event::read()
  → input::handle_key(KeyEvent) → AppAction
  → app.handle_action(AppAction)
       ├── buffer.insert_char / delete_char / save ...
       └── cursor.move_up / move_down / move_left / move_right
  → terminal.draw(|f| ui::render(f, &app))
```

## Módulos e responsabilidades

### `editor/buffer.rs`
- **O quê:** linhas de texto em `Vec<String>`, caminho do arquivo, flag `modified`
- **API pública:** `new()`, `from_file(path)`, `save()`, `insert_char`, `delete_char`, `insert_newline`, `delete_line_break`, `line(row)`, `line_count()`
- **Não sabe sobre:** cursor, UI, crossterm

### `editor/cursor.rs`
- **O quê:** posição `(row, col)` e regras de movimento
- **API pública:** `new()`, `move_up`, `move_down`, `move_left`, `move_right`, `clamp_col`
- **Regras:** nunca ultrapassa limites do buffer; wrap left/right entre linhas
- **Não sabe sobre:** buffer diretamente — recebe `line_count` e `line_len` como parâmetros

### `input.rs`
- **O quê:** mapeia `crossterm::event::KeyEvent` para `AppAction`
- **API pública:** `handle_key(KeyEvent) -> AppAction`
- **Sem lógica de negócio:** apenas tradução de eventos

### `app.rs`
- **O quê:** estado global do editor, processa `AppAction`
- **API pública:** `App::new(file_path)`, `handle_action(AppAction)`, campos públicos `buffer`, `cursor`, `quit`, `status_message`
- **Orquestra:** chama buffer e cursor, nunca acessa terminal diretamente

### `ui/mod.rs`
- **O quê:** renderiza o estado do `App` usando ratatui
- **API pública:** `render(frame: &mut Frame, app: &App)`
- **Layout:** 3 linhas verticais — título (1), editor (fill), status (1)
- **Não modifica estado:** só leitura do `App`

### `main.rs`
- **O quê:** inicializa terminal, roda event loop, faz cleanup
- **Padrão:** `enable_raw_mode` + `EnterAlternateScreen`, loop, `disable_raw_mode` + `LeaveAlternateScreen`

## Atalhos de teclado (Fase 1)

| Tecla      | Ação             |
|------------|------------------|
| Setas      | Mover cursor     |
| Qualquer char | Inserir texto |
| Enter      | Nova linha       |
| Backspace  | Deletar char     |
| Ctrl+S     | Salvar arquivo   |
| Ctrl+Q     | Sair             |

## Pontos de extensão por fase

| Fase | Módulo novo              | Impacto nos existentes          |
|------|--------------------------|----------------------------------|
| 2    | `explorer/`              | `app.rs` ganha foco ativo       |
| 3    | `palette/`               | `input.rs` adiciona Ctrl+P      |
| 4    | `commands/`              | `app.rs` delega para trait      |
| 5    | `plugins/`               | `commands/` expõe registrar     |
| 6    | `lsp/`                   | `buffer.rs` ganha diagnósticos  |
| 7    | `terminal_pane/`         | layout adiciona painel inferior |
| 8    | `git/`                   | status bar ganha info de branch |
| 9    | `ai/`                    | trait `AiProvider` plugável      |

## Convenções de código

- Erros retornam `Result<T, Box<dyn std::error::Error>>`
- Sem `panic!` em código de produção — propague o erro
- Nomes em inglês no código, português nos commits e docs
- Um `mod.rs` por diretório de módulo para re-exports limpos
