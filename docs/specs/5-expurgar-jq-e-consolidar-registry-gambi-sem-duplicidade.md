# Especificação Técnica - Ticket #5
## Expurgar jq e Consolidar Registry gambi Sem Duplicidade

### Contexto
O container de CI padrão (`gambi.2lp.in/lumen/gost-ci-cross:latest`) não contém o utilitário binário `jq`, gerando erro 127 ao extrair a versão de release do metadata para despacho de cascata ao Kombinat. Além disso, a definição de múltiplos registries apontando para a mesma URL em `.cargo/config.toml` causa conflito no cliente Cargo.

### Objetivos
1. Substituir a invocação de `jq` por extrator nativo em `python3` no `.forgejo/workflows/ci.yml`.
2. Consolidar o registry exclusivamente em `[registries.gambi]` apontando para `sparse+https://gambi.2lp.in/api/packages/lumen/cargo/`.
3. Adicionar fallback para o IP de bridge Docker `172.17.0.1:4040` no dispatch de cascata ao Kombinat.
4. Adicionar teste de integração validando ausência de `jq` e consistência do workflow em `tests/version_spec.rs`.

### Conclusão e Laudo de Fechamento (Fase 9)
Implementação completada com êxito. Todos os testes unitários, testes de integração de workflow e validações passaram sem ressalvas.
