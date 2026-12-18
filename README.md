<div align="center">

# MiniUtils

**Um hub de mini-apps que mora na bandeja do sistema, com mascotes em pixel art que reagem ao que está acontecendo.**

[![CI](https://github.com/pedroluizmossi/hub-app-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/pedroluizmossi/hub-app-rust/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/pedroluizmossi/hub-app-rust?label=vers%C3%A3o)](https://github.com/pedroluizmossi/hub-app-rust/releases)
![Linux e Windows](https://img.shields.io/badge/Linux%20%7C%20Windows-nativo-4fc3f7)
![Rust + Slint](https://img.shields.io/badge/Rust%20%2B%20Slint-ff8a3d)
[![Licença MIT](https://img.shields.io/badge/licen%C3%A7a-MIT-informational)](LICENSE)

<img src="docs/screenshots/painel-neon.png" alt="O painel do MiniUtils no visual Neon: Docker, Sinais vitais, CD Player e To-do rápido" width="820">

[Instalar](#instalar) · [Mini-apps](#mini-apps-incluídos) · [Visuais](#um-visual-para-cada-humor) · [Criar apps](#loja-e-criação-de-apps) · [Desenvolver](#desenvolvimento)

</div>

---

Clique na mascote da bandeja e o hub abre como popup junto do ícone; clique fora ou aperte
Esc e ele some. Lá dentro ficam pequenos apps (Docker, sinais vitais, música, tarefas…) que
você liga, desliga e arruma numa grade. Cada um tem uma mascote que dorme quando está tudo
calmo, fica agitada sob carga e entra em alarme quando algo dá errado. A bandeja mostra
sempre a mascote do app em pior estado, então dá para saber que um container caiu sem abrir
nada.

O MiniUtils é a reescrita do plasmoid CyberDock em **Rust + Slint**, sem depender do KDE.

- **Leve:** um único binário (release), ~50 MB na bandeja e ~60 MB com a janela aberta, dos
  quais só ~12 MB são memória própria (o resto é o executável, compartilhado). App desligado
  não desenha, não tem timer e não coleta dado.
- **Nativo no Linux e no Windows:** KDE, XFCE, Cinnamon, MATE e GNOME (com a extensão
  AppIndicator); Windows 10 e 11.
- **Extensível:** plugins e apps da comunidade se instalam pela loja, sem recompilar o hub.
- **Seguro por padrão:** um plugin só roda os programas que declara, sem shell. Acesso total
  é declarado e aparece em destaque antes de instalar.

## Mini-apps incluídos

| App | O que faz | Começa |
|---|---|---|
| **Docker** | Containers e stacks com ações rápidas: iniciar, parar, reiniciar, logs e shell. Notifica quando algo cai, entra em loop ou fica *unhealthy*. | ligado |
| **Kubernetes** | O que roda no cluster local (minikube, kind, k3d…) pelo `kubectl`: workloads por namespace, prontos x/y, estado em palavras (`CrashLoopBackOff`, `OOMKilled`), reinícios e idade, problemas primeiro. Para e inicia (volta ao número de réplicas de antes), reinicia e abre os logs. Notifica quando algo falha. | desligado |
| **Sinais vitais** | CPU, RAM, GPU (NVIDIA ou AMD), disco e rede, cada um com a própria mascote, histórico do último minuto e temperatura. | ligado |
| **CD Player** | O que está tocando (MPRIS no Linux, controles de mídia no Windows): disco em pixel art girando com a capa do álbum no rótulo, faixa, progresso (clique para pular) e controles. Pode pôr a música no menu da bandeja. | ligado |
| **Assinaturas de IA** | Janelas de uso do Codex, Claude Code e OpenCode Go e créditos do Kiro, com previsão de quando o limite acaba. [Detalhes](#assinaturas-de-ia) | desligado |
| **Portas abertas** | Quem escuta em cada porta, se é só local ou aberta para a rede, atalho para abrir no navegador e botão de encerrar (dois cliques). | desligado |
| **To-do rápido** | Lista curta de tarefas: Enter acrescenta, clique marca como feita, e a mascote comemora quando a lista zera. | desligado |
| **Terminal** | Seu shell numa janela do MiniUtils, nas cores do tema: várias abas, histórico com a roda do mouse, seleção com o mouse, copiar e colar (Ctrl+Shift+C/V); o fundo do visual atrás do texto e, se quiser, efeito CRT, chuva e a mascote reagindo ao shell. Com o renderizador OpenGL (Configurações › Sistema), shaders na GPU em sequência, escolhidos e ajustados na [Biblioteca](#biblioteca): doze embutidos (CRT, Bloom, rastro do cursor, escurecer sem foco, tom do tema, falha no erro, fósforo, pontilhado, chuva, varredura, vinheta do humor e cenas em pixel art) e os seus, no formato do Ghostty (cursor, cores e paleta incluídos). O shell continua rodando com a janela fechada, e o cartão mostra as últimas linhas. | desligado |
| **Agentes de IA** | Sessões do Claude Code, Codex, OpenCode e Oh My Pi (OMP): quem trabalha (e em quê), quem espera por você e quem terminou, com os subagentes e os workflows do Claude Code (fases e agentes de cada uma). Abre a pasta, um terminal ou retoma a sessão. | desligado |

Os apps desligados se ligam em **Configurações › Apps**.

<p align="center">
  <img src="docs/screenshots/portas.png" alt="O app Portas abertas mostrando node, vite, postgres e nginx" width="640">
</p>

<details>
<summary><b>Mais sobre o app Agentes de IA</b></summary>

Cada sessão é um cartão com o que a ferramenta informa (no Claude: modelo, esforço, branch,
tokens, duração do último turno, último pedido e os subagentes), e a última ferramenta usada
aparece sem o comando inteiro. Clicar no cartão mostra as opções: abrir a pasta do projeto,
abrir um terminal nela e, numa sessão livre do Codex, OpenCode ou OMP, retomar a sessão. O app
só consulta os dados locais das ferramentas, sem mexer na configuração delas, e pode
notificar quando um agente termina ou espera por você.

No OMP, o painel lê os registros de sessão do perfil que o MiniUtils herdou (o padrão se
nenhum perfil estiver configurado). Mostra modelo, último pedido, resumo das ferramentas,
linha do tempo, tokens de entrada/saída/cache e a duração do último turno registrado.
Os tokens incluem os usos auxiliares gravados na sessão. Os subagentes persistidos
aparecem em árvore; clique num deles para ver a conversa, o resultado salvo e a prévia do
patch, quando disponíveis. A prévia é só leitura e não aplica alterações.
O painel usa `omp session lease` para identificar sessões que ainda pertencem a um processo
do OMP e só oferece **Retomar sessão** quando a consulta confirma que estão livres.
Sessões ainda não gravadas e pedidos de aprovação ao vivo não aparecem como tais no painel.

</details>

## Mascotes que têm humor

<img src="docs/screenshots/mascote-neko.gif" alt="A mascote Neko animada em todos os temas de cor" align="right" width="360">

Todo app tem uma mascote, e cada mascote tem cinco humores:
`sleep` < `idle` < `happy` < `busy` < `alarm`.

O app decide o humor pelo próprio estado (o Docker dorme sem containers e entra em alarme
quando algo cai) e a bandeja mostra o pior de todos. As mascotes também **conversam**: cada
app conta fatos sobre si (um problema, uma previsão, uma recuperação) e o hub decide quem
fala e quando. Clique numa mascote para ela falar.

São mais de trinta mascotes, de neko e capivara a chaleira e cogumelo, e cada app escolhe a
sua em Configurações.

Dá para trazer as suas, em pixel art de qualquer tamanho (16×16, 32×32, 64×64…): folhas
PNG com os quadros lado a lado, uma por animação, em `mascots/<nome>/` na pasta de dados.
`miniutils --import-mascot <pasta>` copia um pacote (um personagem por subpasta) e escreve
a configuração; elas entram em todo seletor de mascote e andam como subagentes no app de
agentes. Ficam só na sua máquina: confira a licença do pacote antes de publicar o desenho em
outro lugar. O formato está no [DESIGN.md](DESIGN.md#mascotes-importadas-png).

<br clear="right">

## Um visual para cada humor

O visual da janela muda tudo de uma vez: moldura, fundo, fontes e as cores dos apps. Escolha em
**Configurações › Aparência**.

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/painel-neon.png" alt="Visual Neon"><br><b>Neon</b>: cyberpunk, cantos cortados</td>
    <td align="center"><img src="docs/screenshots/visual-terminal.png" alt="Visual Terminal"><br><b>Terminal</b>: fósforo verde e prompt</td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/visual-aconchego.png" alt="Visual Aconchego"><br><b>Aconchego</b>: casinha de madeira, tema claro</td>
    <td align="center"><img src="docs/screenshots/visual-noite-chuvosa.png" alt="Visual Noite chuvosa"><br><b>Noite chuvosa</b>: lua, prédios e chuva</td>
  </tr>
</table>

Além desses, vêm **Synthwave**, **Gelo**, **Vaporwave** e **Akira**, que reaproveitam os
mesmos fundos com outras cores, e sete visuais planos nas paletas de editor **Gruvbox Dark**,
**Catppuccin Mocha**, **Nord**, **Rosé Pine**, **Everforest Dark**, **Kanagawa Wave** e
**Tokyo Night**. Apps com o tema "Acompanha a janela" mudam junto; quem quiser
fixa um tema por app. Na mesma tela dá para trocar a **cor de destaque** (ajustada ao visual
para continuar legível), o **tamanho do texto** (90 a 125%) e desligar o **fundo animado**
(chuva, estrelas que piscam, varredura do tubo).

Temas, visuais e fundos também podem ser seus, sem recompilar: arquivos `.toml` em
`themes/`, `skins/` e `backdrops/` na pasta de dados (`miniutils --dirs` mostra onde). Há
um exemplo de cada em [examples/appearance](examples/appearance), e o formato está no
[DESIGN.md](DESIGN.md#temas-visuais-e-fundos-por-arquivo).

## Biblioteca

A **Biblioteca** (botão **Library** no topo das Configurações, ao lado da Loja de plugins,
ou o botão de um ajuste que aponta para ela) é a janela de tudo o que você escolhe, vê e
edita como arquivo: **shaders**, **temas dos apps**, **visuais da janela**, **fundos** e
**mascotes**. Cada item diz de onde vem (embutido, seu ou da loja) e, se o arquivo não
carrega, o porquê, ali mesmo.

- **Copiar para editar** põe na sua pasta uma cópia de um item embutido (um tema ou visual
  vira um arquivo que parte dele, com `base`) e **Abrir arquivo** abre no editor do sistema.
  O que você salva aparece sozinho (shaders) ou depois da releitura que a Biblioteca faz.
- **Importar…** copia arquivos `.glsl` ou `.toml` para a pasta do tipo.
- **Shaders**: com o renderizador OpenGL, a prévia roda o shader sobre um texto de exemplo.
  **Adicionar ao Terminal** põe o shader na sequência do Terminal (a ordem muda com as
  setas). Os `#define` numéricos do shader viram **ajustes** com controle deslizante: o
  comentário acima de cada um vira o rótulo e um `[min, max]` ali, a faixa. O valor ajustado
  vai para a config (`[shader_params.<shader>]`); o arquivo não muda. Um `.toml` ao lado do
  shader (`nome.toml`, ou `shader.toml` numa pasta `nome/`) pode dar nome, autor, licença e
  rótulos ou faixas próprias (`[params.NOME]`). Erro de compilação aparece no item.
- **Shaders embutidos**: CRT, Bloom, **Rastro do cursor** (um rastro quando o cursor salta),
  **Escurecer sem foco**, **Tom do tema** (puxa a tela para as cores do tema sem perder a
  leitura), **Falha no erro** (um tremor curto quando o shell toca o sino ou um comando
  falha; o comando falho só é visto em shells que marcam o prompt com OSC 133, como fish,
  starship ou a integração do Ghostty), **Fósforo** (o que sai da tela some devagar),
  **Pontilhado** (pixel art em quatro cores do tema) e, de ambiente, **Chuva**,
  **Varredura** (uma faixa de luz desce a tela de tempos em tempos) e **Vinheta do humor**
  (os cantos pulsam na cor do humor da mascote). Os de ambiente se mexem sozinhos, então a
  janela redesenha a cada quadro enquanto aparece.
- **Cenas em pixel art** (de Pedro Mossi): uma paisagem atrás do texto, nas cores do tema
  (cidade, campo, montanhas e lago, litoral, avenida), com chuva, céu limpo ou neblina e
  manhã, tarde ou noite. Nos ajustes, **Cena** pode ser fixa, **revezar** de tempos em
  tempos (cada aba começa numa cena diferente) ou **uma nova a cada aba**; **Clima** fixo ou
  revezando; **Horário** pelo relógio ou fixo. Com ela na sequência, o Terminal pinta o
  fundo liso no lugar do fundo do visual, e ela roda antes dos outros shaders.
- **Para quem escreve shaders**: além do que o Ghostty passa, há `iTimeError` (quando foi o
  último erro, no relógio do `iTime`), `iChannel1` (o que o próprio shader desenhou no
  quadro anterior), `iMoodColor` (a cor do humor da mascote da janela, no tema do app) e
  `iSeed` (o número da aba: cada aba nova recebe o seguinte). Um shader que usa o relógio
  só para animar depois de um evento (cursor, foco, erro) pode dizer
  `#pragma miniutils events`: a janela então só redesenha a cada quadro por 2,5 s depois
  de cada evento, em vez de o tempo todo. Um que desenha o fundo sob o texto diz
  `#pragma miniutils background`. No `.toml` ao lado, `[params.NOME.options]` (ex.:
  `"0" = "Cidade"`) transforma um ajuste numa lista; trocar a opção não recompila o shader.
- **Mascotes**: suas mascotes num lugar só: importa uma pasta ou um `.zip` baixado
  (mascotes em código e sprites PNG), renomeia, escolhe a animação de cada humor, as cores
  que seguem o tema, onde os subagentes param, e coloca a mascote num app, numa página ou
  na bandeja.

## Instalar

Uma linha instala (ou atualiza) a última versão de
[Releases](https://github.com/pedroluizmossi/hub-app-rust/releases), só para o seu usuário e
sem senha de administrador. O script confere a soma SHA-256 do pacote antes de instalar.

**Linux** (x86_64, glibc 2.35+: Ubuntu 22.04+, Fedora 36+, Debian 12+, Arch…)

```bash
curl -fsSL https://raw.githubusercontent.com/pedroluizmossi/hub-app-rust/master/install.sh | sh
```

Instala em `~/.local/bin/miniutils`, com atalho no menu de aplicativos.

**Windows 10 ou 11** (PowerShell)

```powershell
irm https://raw.githubusercontent.com/pedroluizmossi/hub-app-rust/master/install.ps1 | iex
```

Instala em `%LOCALAPPDATA%\Programs\MiniUtils`, com atalho no Menu Iniciar. Se o MiniUtils
estiver aberto, ele é fechado para a troca e aberto de novo na bandeja.

> [!NOTE]
> O executável do Windows não é assinado. Baixado pelo navegador, o Windows pode mostrar o
> aviso do SmartScreen: clique em **Mais informações › Executar assim mesmo**.

Também dá para baixar o `.tar.gz` ou o `.zip` do Release e rodar o `miniutils` de dentro da
pasta.

<details>
<summary><b>Desinstalar</b> (a configuração é mantida)</summary>

```bash
# Linux
curl -fsSL https://raw.githubusercontent.com/pedroluizmossi/hub-app-rust/master/install.sh | sh -s -- --uninstall
```

```powershell
# Windows
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/pedroluizmossi/hub-app-rust/master/install.ps1))) -Uninstall
```

</details>

<details>
<summary><b>Requisitos</b> do que cada app usa</summary>

**Linux**

- Uma bandeja do sistema (StatusNotifierItem): KDE, XFCE, Cinnamon e MATE já têm. No GNOME,
  instale a extensão *AppIndicator*. Sem bandeja, o hub continua funcionando como janela.
- Docker acessível sem `sudo` (usuário no grupo `docker`).
- `kubectl` no PATH, apontando para o cluster, para o app Kubernetes (usa o contexto atual).
- Um player MPRIS para o CD Player (Firefox, Chromium, VLC, mpv, Spotify…). Sem player, o app
  mostra "sem disco".
- `nvidia-smi` para GPUs NVIDIA. Placas AMD são lidas direto do driver `amdgpu`.
- Um terminal para os botões de logs e shell: usa `$TERMINAL` ou detecta konsole,
  gnome-terminal, kgx, xfce4-terminal, alacritty, kitty, foot e outros.
- Portas abertas usa o `ss`; sem root, só aparecem os processos do seu usuário.

**Windows** (o mesmo código, com o equivalente nativo de cada parte)

- Ícone na área de notificação: clique abre o popup, clique direito abre o menu.
- Docker Desktop para o app Docker (`docker` no PATH).
- `kubectl` no PATH para o app Kubernetes (o do Docker Desktop serve).
- CD Player pelos controles de mídia do sistema, o que aparece no painel de volume.
- `nvidia-smi` para GPUs NVIDIA. Placas AMD e Intel ainda não são lidas no Windows.
- Sinais vitais sem carga média e sem temperatura da CPU (o Windows não as entrega sem driver
  ou privilégio).
- Portas abertas pelo `netstat`; "encerrar" fecha o processo na hora.
- Logs e shell abrem no Windows Terminal (`wt`) ou, sem ele, no console clássico.

</details>

## Usar no dia a dia

<img src="docs/screenshots/configuracoes.png" alt="A tela de Configurações" align="right" width="420">

- **Abrir:** clique na mascote da bandeja. O popup some ao clicar fora ou com Esc; o alfinete
  o mantém aberto.
- **Arrumar a grade:** o botão de layout (ícone de grade) liga o modo de edição. Arraste cada
  app pelo topo e puxe as bordas para mudar o tamanho; as setas movem e Shift + setas
  redimensiona.
- **Páginas:** separe os apps em páginas (Geral, Dev…), numa barra à esquerda, à direita ou embaixo, ou em abas no cabeçalho.
- **Configurar:** a engrenagem abre as Configurações: aparência, sistema, páginas e as opções de
  cada app.
- **Iniciar com o sistema:** **Configurações › Sistema › Iniciar com o sistema** abre só na
  bandeja ao entrar na sessão.
- **Onde a janela abre:** em **Configurações › Sistema › A janela abre**: junto do ícone da
  bandeja (padrão), no centro da tela, num canto ou onde você a deixou da última vez.
- **Como um app de desktop:** **Configurações › Sistema › App de desktop** põe a janela na
  barra de tarefas e no Alt+Tab, sem ficar por cima das outras nem sumir ao clicar fora; o
  ícone da bandeja minimiza e restaura, e fechar deixa o MiniUtils na bandeja. (No Wayland
  nativo, quem decide a posição e a barra de tarefas é o sistema.)
- **Atalho de teclado:** com o MiniUtils aberto, `miniutils --toggle` abre e fecha a janela, e
  `miniutils --tab <nome>` traz a janela naquela página (pelo nome dela ou de um app nela, ex.
  `Geral`, `docker`), em `apps` ou em `store`. Ligue esses comandos a atalhos do sistema.
- **No Hyprland** (0.56 ou mais novo) o MiniUtils roda em Wayland nativo e pede a posição ao
  próprio Hyprland: abre junto do ícone da bandeja sem regra nenhuma na sua config, e some só com um clique
  fora (enquanto está aberto, o foco do teclado deixa de seguir o mouse). Cada
  janela leva uma tag, para as suas regras: `miniutils-popup` (o popup), `miniutils-app` (como
  app de desktop) e `miniutils-detail` (terminal, detalhes de agente, mascotes); ex.:
  `match = { tag = "miniutils-detail" }`.
- **Numa barra ou script (Linux):** o socket da instância (`$XDG_RUNTIME_DIR/miniutils.sock`)
  responde `status` com uma linha de JSON (janela aberta, fixada, humor, mascote, mídia e, por
  app, humor e resumo) e `subscribe` com uma linha agora e outra a cada mudança. Ex.:
  `echo status | socat - UNIX-CONNECT:$XDG_RUNTIME_DIR/miniutils.sock`.

<br clear="right">

<details>
<summary><b>Linha de comando e variáveis de ambiente</b></summary>

```text
--hidden              inicia só na bandeja (para o autostart)
--toggle              esconde a janela se estiver aberta, senão mostra (para um atalho
                      de teclado); com --tab, mostra naquela página
--tab <nome>          abre numa página do painel (pelo nome dela ou de um app nela,
                      ex.: Geral, docker), em apps (configurações) ou em store (loja)
--plugin-dev <pasta>  carrega o plugin da pasta e recarrega ao salvar (ver APPS.md);
                      repita para carregar várias pastas
--import-mascot <pasta>
                      copia folhas PNG (Nome_Animação_N.png) para a pasta de mascotes
--check-mascot <pasta ou .toml>
                      confere uma mascote sem instalar: humores, andar, tema e ações livres
--quit                fecha o MiniUtils aberto como o Sair da bandeja (salva a janela e a
                      configuração); os instaladores usam antes de trocar o programa
--dirs                onde ficam os apps locais, os dados dos apps, a configuração e os registros
--version             mostra a versão (também em Configurações › Sistema)
```

`miniutils --help` mostra também os comandos da loja de plugins (e `--reload`, que faz o
MiniUtils aberto reler a pasta dos apps).

```text
MINIUTILS_NATIVE_WAYLAND=1   usa Wayland nativo em vez de XWayland (o popup perde a posição;
                             no Hyprland já é nativo e mantém a posição: ali, desliga isso)
MINIUTILS_RENDERER=software  desenha por software (ou `opengl`) nesta execução, por cima da
                             escolha em Configurações › Sistema
MINIUTILS_DEBUG=1            registra também os detalhes (foco, janela, debug() dos plugins)
```

</details>

<details>
<summary><b>Configuração e registros (logs)</b></summary>

A configuração fica em `~/.config/miniutils/config.toml`. A linha `name = "MiniUtils"` muda o
nome exibido na janela, na bandeja e nas notificações.

Avisos, erros e travamentos vão para um arquivo, além do terminal:

- Linux: `~/.local/state/miniutils/miniutils.log`
- Windows: `%LOCALAPPDATA%\miniutils\logs\miniutils.log`

O botão **Abrir registros** em Configurações › Sistema abre a pasta. Ao relatar um problema,
mande esse arquivo e a versão. Passando de 1 MiB, o arquivo vira `miniutils.1.log` e um novo
começa. `MINIUTILS_DEBUG=1` registra também os detalhes.

</details>

## Assinaturas de IA

O app consulta diretamente os serviços usando os logins locais dos clientes oficiais, e só
enquanto está ligado: Claude, Codex e OpenCode a cada três minutos, Kiro a cada quinze.
**Atualizar** antecipa as leituras, respeitando a pausa após um HTTP 429. Nenhuma conversa é
lida ou salva.

Quando o ritmo da última hora indica que um limite acaba antes de renovar, a janela mostra a
previsão ("Acaba ~16:10 · renova 18:00"). Se o ritmo dos últimos vinte minutos aponta o
mesmo, a mascote fica agitada mesmo abaixo do percentual configurado e avisa as outras.

> [!IMPORTANT]
> Os endpoints de Claude, Codex e Kiro não são públicos e podem mudar.
>
> O Claude usa o login OAuth de `~/.claude/.credentials.json` (ou `CLAUDE_CONFIG_DIR`). Se o
> token estiver vencendo, o MiniUtils tenta renová-lo e grava o resultado no mesmo arquivo,
> preservando os demais campos. Isso compartilha credenciais com o Claude Code: se os dois
> renovarem ao mesmo tempo, pode ser preciso entrar de novo no Claude. Não imprima nem
> compartilhe esse arquivo.

<details>
<summary><b>Detalhes de cada serviço</b></summary>

- **Claude:** o uso direto não exige uma sessão ativa do Claude Code.
- **Codex, Kiro e OpenCode:** o MiniUtils lê as credenciais existentes sem renová-las. Quando
  expirarem, atualize o login no cliente correspondente; o cartão informa a falha.
- **Kiro:** a variável `KIRO_API_KEY` tem prioridade sobre o login OAuth no banco do Kiro e
  precisa estar no ambiente em que o MiniUtils é iniciado. O cartão mostra os créditos
  incluídos, sem somar créditos adicionais.
- **Falhas:** numa falha de conexão, o último valor é marcado como antigo; numa falha de
  autenticação, a leitura anterior é removida.
- **Previsão:** precisa de quinze minutos de leituras, só vale para janelas com horário de
  renovação e pode ser desligada nas opções do app. Ao lado do percentual, uma linha fina
  mostra o uso da última hora. No modo compacto, o texto e a linha não aparecem.

</details>

## Loja e criação de apps

<img src="docs/screenshots/loja.png" alt="A loja de plugins com o índice assinado e os plugins disponíveis" align="right" width="420">

Plugins e apps da comunidade se instalam pela
[loja](https://github.com/pedroluizmossi/miniutils-store), sem recompilar o hub. O índice é
assinado, cada plugin aponta para um commit revisado, e antes de instalar o hub mostra o que
o plugin vai executar, os domínios que acessa e os dados que lê. Também pelo terminal:
`miniutils --store` lista o índice, e `--install <id>`, `--update <id>` e `--remove <id>`
instalam, atualizam e removem (`miniutils --help` mostra todas as opções; os nomes antigos,
como `--store` e `--install`, continuam valendo).

Sem a loja: `miniutils --install-from <repo> <tag> [--path p]` instala direto do repositório do
autor. Faz as mesmas conferências de uma instalação da loja (commit exato da tag, clone sem
hooks, manifesto válido, tela que abre e, em app externo, executáveis só do Release da tag,
com o SHA-256 do `registry-entry.json` dele apontando para o mesmo commit), mas **ninguém
revisou nem assinou** o código: só o autor responde por ele, e você assume o risco. Sem
`--yes` o comando pede para digitar o id do app; com `--yes` é preciso também
`--i-accept-the-risk`. Para atualizar, rode de novo com a tag nova (o resumo mostra a versão
e as permissões novas). Em Configurações o app aparece com a etiqueta "sem revisão".

Há quatro jeitos de estender o hub; comece pelo mais simples que resolve:

| Tipo | A lógica é | Chega por |
|---|---|---|
| **Plugin simples** | a saída de um comando, só com manifesto | loja |
| **Plugin com tela** | uma tela própria e um script Rhai isolado | loja |
| **App externo** | um executável seu, em qualquer linguagem, com acesso total | loja, com SHA-256 conferido |
| **Mini-app embutido** | Rust compilado dentro do hub | pull request |

Cada app guarda o que precisa numa pasta de dados só dele, que o hub cuida: chave-valor ou
um banco SQLite (plugins com tela) e arquivos (apps externos). Sobrevive a atualizar; nas
Configurações dá para ver quanto cada app guarda, exportar e apagar, e remover um app
pergunta se os dados ficam. Ver [APPS.md › Dados que duram](APPS.md#dados-que-duram-data).

Um app também pode ser local, sem loja: uma pasta com o nome do `id` dentro de
`~/.local/share/miniutils/plugins/` (Windows: `%APPDATA%\miniutils\plugins\`), e depois
**Configurações › Sistema › Recarregar**. Ver
[APPS.md › Apps locais](APPS.md#apps-locais-sem-a-loja).

O guia completo, com o que cada tipo pode fazer e um exemplo de cada, está em
[APPS.md](APPS.md). Apps externos e o SDK `miniutils-app` ficam no
[miniutils-apps](https://github.com/pedroluizmossi/miniutils-apps).

<br clear="right">

## Desenvolvimento

Precisa de Rust (via [rustup](https://rustup.rs)).

```bash
cargo build --release
./target/release/miniutils
```

No Windows, o mesmo comando gera `target\release\miniutils.exe`. Para rodar os testes:

```bash
cargo test
```

| Documento | O que tem |
|---|---|
| [ARCHITECTURE.md](ARCHITECTURE.md) | Princípios, visão geral, estrutura de pastas e roteiro |
| [DESIGN.md](DESIGN.md) | Como criar visuais, temas, telas, mini-apps e mascotes |
| [APPS.md](APPS.md) | Os quatro tipos de app, manifesto, provedores e exemplos |
| [AGENTS.md](AGENTS.md) | Regras para agentes de código: compilar, validar e ver a interface |

<details>
<summary><b>CI e lançamentos</b></summary>

- **CI** (`.github/workflows/ci.yml`): todo push em `master` e todo pull request roda
  `cargo clippy` (aviso reprova) e `cargo test` em Ubuntu e Windows.
- **Lançamento** (`.github/workflows/release.yml`): é automático. Todo push em `master` com o
  CI verde vira uma versão nova, sem commit de versão: o `tools/next-version.sh` lê os commits
  desde a última tag `vX.Y.Z` (`feat:` → 0.5.5 vira 0.6.0; `fix:`/`perf:` → 0.5.6; `docs:`,
  `ci:`, `chore:` e afins sozinhos não lançam nada), o workflow escreve essa versão no
  `Cargo.toml` só para compilar (no repositório ela fica `0.0.0-dev`), compila nos dois sistemas
  e publica um Release com `miniutils-<versão>-linux-x86_64.tar.gz`,
  `miniutils-<versão>-windows-x86_64.zip` e as somas SHA-256, criando a tag. O `install.sh` e o
  `install.ps1` dependem desses nomes de arquivo; mudou um, mude os dois.

  Uma tag enviada à mão ainda lança exatamente aquela versão (com hífen, `v0.7.0-rc1`, sai como
  pré-lançamento), desde que o CI tenha passado no commit:

  ```bash
  git tag v0.7.0-rc1 && git push origin v0.7.0-rc1
  ```

  Rodar o workflow à mão (aba Actions) só gera os pacotes como artefatos, sem publicar.

</details>

## Licença

MIT. A interface usa o [Slint](https://slint.dev) sob a Royalty-free Desktop License. As
fontes embutidas (Chakra Petch, JetBrains Mono e Pixelify Sans, em `ui/fonts/`) são
distribuídas sob a SIL Open Font License; as licenças estão na mesma pasta.

<sub>As capturas usam dados de demonstração.</sub>
