# forja — Regras para Agentes Claude

Este arquivo define as regras obrigatórias para qualquer agente que trabalhe neste projeto.

## Regras obrigatórias

- Usar **Rust estável** (não nightly, não features instáveis)
- Usar **Ratatui** para toda UI de terminal
- **Arquitetura modular**: cada módulo tem responsabilidade única (ver ARCHITECTURE.md)
- Não criar abstrações antes de precisar delas: 3 usos concretos justificam uma abstração
- Não usar macros complexas; prefira funções comuns e structs explícitas
- **Não adicionar IA** antes da Fase 9
- **Não adicionar plugins** antes da Fase 5
- **Não adicionar sistema de configuração** antes da Fase 3
- Priorizar código legível sobre código "inteligente"
- Sempre gerar testes para módulos centrais (`buffer`, `cursor`, `app`)
- Manter tempo de startup abaixo de **200ms**
- Commits seguem **Conventional Commits**: `feat:`, `fix:`, `docs:`, `test:`, `refactor:`
- Não se adicionar como co-author nos commits

## Visual — padrão obrigatório

O forja deve ter visual rico inspirado no **Oh-My-Zsh**. Essa é uma prioridade de produto, não detalhe.

- Usar **Nerd Font / Powerline symbols** em barras e separadores: ``, ``, `▶`, ``, ``, ``
- Paleta de cores consistente e com contraste — nunca plain/sem cor
- Status bar e title bar com ícones e separadores visuais (estilo powerline)
- Cada painel deve ter identidade visual clara (borda, cor de fundo ou separador)
- Nunca usar texto puro onde um símbolo comunica melhor
- Se adicionar um widget novo, ele deve combinar com o estilo geral

Referência de estilo: Oh-My-Zsh com tema Powerlevel10k.

## O que não fazer

- Não adicionar `unwrap()` em código de produção — use `?` ou trate o erro
- Não duplicar lógica entre módulos — se algo aparece duas vezes, extraia
- Não misturar responsabilidades: UI não acessa disco, buffer não conhece ratatui
- Não adicionar features de fase futura antes da fase correspondente

## Referências

- `ARCHITECTURE.md` — estrutura de módulos e fluxo de dados
- `PHASES.md` — roadmap de 9 fases com status atual
