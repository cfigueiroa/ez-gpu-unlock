# ez-gpu-unlock

> License notice: GPL-2.0-only, because the compatibility data and route logic derive from GPL-2.0 upstreams (see Credits).
> Aviso de licença: GPL-2.0-only, porque os dados de compatibilidade e a lógica das rotas derivam de projetos GPL-2.0 (ver Créditos).

**English** | [Português](#português)

Status: early work in progress. Nothing here unlocks anything yet.

`ez-gpu-unlock` is a Rust orchestrator for the GeForce tensor-core unlock.
It checks your machine against what the upstream projects support, then
guides you through their route. Windows comes first, Linux after that.

Planned commands:

| Command | What it does | Changes your system? |
|---|---|---|
| `doctor` | Detects GPU, firmware, Secure Boot, BitLocker, ESP and display setup, and prints a verdict per upstream route | No |
| `plan` | Lists every step, file and undo action for your machine | No |
| `apply` | Runs the upstream route, only for supported hardware and after you confirm | Yes |
| `verify` / `rollback` | Confirms the result, or undoes it | Yes |

Rules the tool keeps:

- If an upstream compatibility check refuses your machine, the tool reports the refusal and stops. It does not patch or bypass the check.
- It never writes a VBIOS and never ships NVIDIA firmware. Assets come from their original source and are checked against published checksums.
- It is not affiliated with the upstream projects. Report upstream problems to them.

## Credits

| Project | What we use | Why |
|---|---|---|
| [Zagitta/gpu-unlock](https://github.com/Zagitta/gpu-unlock) | Linux route (DKMS module), PCI device table | The original unlock, with 100+ user reports |
| [windows-GPU-UNLOCK/Windows-GPU-UNLOCK](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK) | Windows route (UEFI pre-boot payload), compatibility profiles and checks | The only Windows port with recorded hardware results |

---

## Português

Estado: trabalho inicial em andamento. Nada aqui faz unlock ainda.

`ez-gpu-unlock` é um orquestrador em Rust para o unlock dos tensor cores
das GeForce. Ele confere sua máquina contra o que os projetos de origem
suportam e depois conduz a rota deles. Windows primeiro, Linux depois.

Comandos previstos:

| Comando | O que faz | Altera o sistema? |
|---|---|---|
| `doctor` | Detecta GPU, firmware, Secure Boot, BitLocker, ESP e vídeo, e dá um veredito por rota de origem | Não |
| `plan` | Lista cada passo, arquivo e como desfazer, para a sua máquina | Não |
| `apply` | Roda a rota de origem, só em hardware suportado e depois da sua confirmação | Sim |
| `verify` / `rollback` | Confere o resultado ou desfaz | Sim |

Regras que a ferramenta segue:

- Se uma checagem de compatibilidade do projeto de origem recusa sua máquina, a ferramenta mostra a recusa e para. Ela não remenda nem contorna a checagem.
- Nunca grava VBIOS e nunca distribui firmware da NVIDIA. Os arquivos vêm da fonte original e são conferidos contra os checksums publicados.
- Não tem vínculo com os projetos de origem. Problemas deles vão para eles.

## Créditos

| Projeto | O que usamos | Por quê |
|---|---|---|
| [Zagitta/gpu-unlock](https://github.com/Zagitta/gpu-unlock) | Rota Linux (módulo DKMS), tabela de IDs PCI | O unlock original, com mais de 100 relatos |
| [windows-GPU-UNLOCK/Windows-GPU-UNLOCK](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK) | Rota Windows (payload UEFI pré-boot), perfis e checagens de compatibilidade | O único port Windows com resultados de hardware registrados |
