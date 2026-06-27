# Solana Zero to Hero #2 — Counter Program (Anchor)

Bounty do workshop **"Solana Zero to Hero #2: On-chain na Prática"** (Web3Experts, com Kaue). Programa Anchor simples implementando um counter on-chain, deployado na devnet.

## Estrutura

- [`counter/`](counter/) — workspace Anchor com o programa `counter` ([`programs/counter/src`](counter/programs/counter/src)) e o teste de integração ([`programs/counter/tests/test_initialize.rs`](counter/programs/counter/tests/test_initialize.rs)).
- [`interact/`](interact/) — crate Rust standalone que conecta na devnet via RPC e chama `initialize` e `increment` no programa já deployado.

## O programa

Conta `Counter { count: u64, authority: Pubkey }`, armazenada numa PDA com seed `b"counter"`.

- `initialize`: cria a conta `Counter`, zera `count` e define `authority` como quem pagou pela criação.
- `increment`: incrementa `count` em 1. Só a `authority` pode chamar, e há um teto de `MAX_COUNT = 10`.

## Testes

```bash
cd counter
anchor test
```

O teste [`test_initialize.rs`](counter/programs/counter/tests/test_initialize.rs) usa LiteSVM para simular o programa em memória e valida o fluxo completo: `initialize` (assert `count == 0`) → `increment` (assert `count == 1`).

## Deploy na devnet

- **Program ID**: [`6dvuMLuC7a6Z7WEzEpGwV5Ki2M6xap81LgPVGfqxPGtp`](https://explorer.solana.com/address/6dvuMLuC7a6Z7WEzEpGwV5Ki2M6xap81LgPVGfqxPGtp?cluster=devnet)
- **Transação de deploy**: https://explorer.solana.com/tx/5YuqHLsLYDEuqDqSSEad8c6YZ2c6BRfie8sMEE9t8xiCcXJPWtQkUoCPguRdi3M4Uy96rx9k4w3XDpSMtFncwKtr?cluster=devnet

## Interação com o programa deployado

O script [`interact/src/main.rs`](interact/src/main.rs) conecta à devnet, carrega a wallet local (`~/.config/solana/id.json`), chama `initialize` (se a conta ainda não existir) e em seguida `increment`, imprimindo as assinaturas das transações.

```bash
cd interact
cargo run
```

Execução de referência:

- **Transação `initialize`**: https://explorer.solana.com/tx/66ZJyWXsoRFgyhEhhGjshrFYA4MwAisyNWWCwJNkZpHNbxZKyKPvDV8nK9P6L4nP7KTsXKgZRYSezwjAJL9NfAB5?cluster=devnet
- **Transação `increment`**: https://explorer.solana.com/tx/2LDgqrr7B9s1EBdLp2wtYeY6GfMnPsdEwrCdKHPPvaJJD1Ch79i9cUzYUhZpZqTgn56XFDQxzQyjgiJKLiZMYRN7?cluster=devnet

Resultado: `count` foi de `0` para `1` na conta on-chain.

## Notas

- `anchor init` (versão `anchor-cli 1.1.2`) já gera o template de um counter com `initialize`/`increment` e teste via LiteSVM em Rust puro (sem framework de testes em TypeScript).
- O script de interação foi escrito em Rust (em vez de TypeScript) porque o ambiente de desenvolvimento usado não tinha acesso confiável ao registry do npm (falha de verificação de certificado TLS); o crate `solana-client` via Cargo funcionou normalmente.
