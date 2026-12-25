# Pandora

[![Versão](https://img.shields.io/github/v/release/Black-Ghost-Corp/pandora?sort=semver&label=vers%C3%A3o)](https://github.com/Black-Ghost-Corp/pandora/releases/latest)
[![Licença](https://img.shields.io/badge/licen%C3%A7a-Apache%202.0-blue.svg)](LICENSE)
![Plataforma](https://img.shields.io/badge/Windows-10%20%7C%2011%20(64%20bits)-0078D4)

[English](README.md) | **Português**

![Pandora: um pendrive, IA sem internet. À esquerda, o chat rodando com o Qwen3.5 4B; à direita, o programa no pendrive e a medição de 0 conexões externas.](.github/assets/pandora-hero.pt-BR.png)

A Pandora transforma um pendrive num chat de IA particular para Windows. Você conecta, abre um arquivo e conversa com uma IA que roda **no seu próprio computador**, sem instalar nada e sem internet.

Ela vê o que o computador tem, sugere um modelo (o arquivo que contém a IA) e abre o chat no navegador. A sugestão é só uma dica: dá para carregar qualquer modelo no formato GGUF, inclusive um que não caiba bem.

### [⬇ Baixar a Pandora para Windows](https://github.com/Black-Ghost-Corp/pandora/releases/latest/download/Pandora-windows-x64.zip) (23 MB)

Depois, siga o [passo a passo](#passo-a-passo). Não é preciso saber programar.

> [!IMPORTANT]
> As conversas ficam salvas no pendrive **sem senha nem criptografia**. Quem pegar o pendrive consegue ler todas. Veja [Suas conversas](#suas-conversas).

## Sumário

- [Por que a Pandora](#por-que-a-pandora)
- [O que você precisa](#o-que-você-precisa)
- [Passo a passo](#passo-a-passo)
- [O que há na tela](#o-que-há-na-tela)
- [Modelos](#modelos)
- [Suas conversas](#suas-conversas)
- [Atualizar](#atualizar)
- [Privacidade](#privacidade)
- [Problemas comuns](#problemas-comuns)
- [Limites conhecidos](#limites-conhecidos)
- [Montar pelo código](#montar-pelo-código)
- [Desenvolver](#desenvolver)
- [Contribuir](#contribuir)
- [Licença](#licença)

## Por que a Pandora

- **Particular.** A Pandora e o motor não acessam a internet. O que você escreve fica no computador e no pendrive.
- **Portátil.** Tudo cabe numa pasta. Leve de um computador a outro, com os seus modelos e conversas.
- **Nada para instalar.** Sem conta, sem configuração, sem senha de administrador.
- **Ela sugere, você decide.** Lê a memória e a placa de vídeo e indica um modelo que deve rodar bem. Nenhuma escolha é bloqueada.
- **Em português e inglês.** A tela abre em português se o seu Windows estiver em português; senão, em inglês. Um botão troca na hora.
- **Código aberto.** Apache 2.0, com o motor do [llama.cpp](https://github.com/ggml-org/llama.cpp).

## O que você precisa

| | |
|---|---|
| Computador | Windows 10 ou 11 de 64 bits |
| Memória livre (RAM) | uns 2,5 GB para o modelo menor (2B) ou 4 GB para o maior (4B) |
| Placa de vídeo | opcional; com uma dedicada, as respostas saem bem mais rápido |
| Navegador | Edge, Chrome, Brave ou Firefox atualizado (de meados de 2024 em diante) |
| Pendrive | 8 GB ou mais. A Pandora com os dois modelos ocupa 4,1 GB |

Um pendrive USB 3 abre os modelos bem mais rápido que um USB 2.0. Sem pendrive? Uma pasta do computador também serve.

## Passo a passo

Os passos 1 a 3 você faz uma vez só, com internet. Depois disso, tudo funciona sem ela.

### 1. Baixe a Pandora

Clique em **[Pandora-windows-x64.zip](https://github.com/Black-Ghost-Corp/pandora/releases/latest/download/Pandora-windows-x64.zip)** e espere o download terminar. Se o navegador avisar que o arquivo não é baixado com frequência, escolha **Manter**. No Edge, passe o mouse sobre o download, clique em **⋯**, depois em **Manter**, e confirme.

<details>
<summary>Opcional: conferir se o arquivo chegou inteiro</summary>

No PowerShell, rode o comando abaixo e compare o resultado com o arquivo [SHA256SUMS](https://github.com/Black-Ghost-Corp/pandora/releases/latest/download/SHA256SUMS) da versão, que abre no Bloco de Notas. Maiúsculas e minúsculas não fazem diferença:

```powershell
Get-FileHash "$HOME\Downloads\Pandora-windows-x64.zip"
```

</details>

### 2. Extraia no pendrive

1. Conecte o pendrive e veja a letra dele no Explorador de Arquivos. Este guia usa `E:`; se a sua for outra, use a sua.
2. Abra a pasta **Downloads**, clique com o botão direito em `Pandora-windows-x64.zip` e escolha **Extrair Tudo**.
3. No campo do destino, apague o que estiver lá, escreva `E:\` e clique em **Extrair**.

O pendrive agora tem uma pasta `Pandora`. Os seus outros arquivos continuam lá, e nada é formatado.

### 3. Baixe um modelo

O modelo é a IA em si e vem num arquivo separado. Escolha um:

| O seu computador | Modelo | Tamanho |
|---|---|---|
| Placa de vídeo dedicada com 6 GB ou mais | [Qwen3.5 4B](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf?download=true) | 2,7 GB |
| Qualquer outro | [Qwen3.5 2B](https://huggingface.co/unsloth/Qwen3.5-2B-GGUF/resolve/main/Qwen3.5-2B-Q4_K_M.gguf?download=true) | 1,3 GB |

Para ver a sua placa de vídeo, tecle **Ctrl+Shift+Esc**, abra **Desempenho**, clique em **GPU** e veja a **Memória de GPU dedicada**. Continua na dúvida ou vai usar o pendrive em vários computadores? Baixe os dois, e a Pandora sugere um em cada computador.

Quando o download terminar, copie o arquivo `.gguf` da pasta **Downloads** para a pasta `modelos`, dentro de `Pandora`. O pendrive deve ficar assim:

```text
E:\Pandora
├── Pandora.exe      é este que você abre
├── modelos          aqui ficam os modelos (arquivos .gguf)
├── runtime          o motor que roda os modelos
├── licencas         licenças de terceiros
├── LEIA-ME.txt      ajuda rápida em português
└── READ-ME.txt      ajuda rápida em inglês
```

### 4. Abra a Pandora

Abra a pasta `Pandora` no pendrive e dê dois cliques em **`Pandora.exe`** (o Windows pode mostrar só **Pandora**).

> [!NOTE]
> Na primeira vez, o Windows pode mostrar um aviso com o título **O Windows protegeu o computador**, porque a Pandora ainda não tem assinatura digital. Se você baixou desta página, clique em **Mais informações** e depois em **Executar assim mesmo**.

O chat abre numa janela do navegador e o modelo começa a carregar. Enquanto carrega, aparece uma porcentagem ou a palavra **carregando** ao lado do nome do modelo, no topo. Quando ela some, o modelo está pronto:

![Primeira tela da Pandora: o nome do modelo no topo, a caixa de mensagem no meio e a lista de conversas à esquerda.](.github/assets/first-screen.pt-BR.png)

A tela apareceu em inglês? Clique em **Português**, o botão com o globo, embaixo à esquerda. Se a barra lateral estiver escondida, abra-a pelo ícone no canto superior esquerdo. A escolha fica salva no pendrive.

O carregamento depende do pendrive. Num USB 2.0, o modelo 4B levou 75 segundos na primeira vez e 4 segundos ao reabrir em seguida.

### 5. Converse

Escreva a mensagem e tecle **Enter**. **Shift+Enter** pula uma linha. Você já pode ir escrevendo enquanto o modelo carrega, mas a mensagem só vai quando ele estiver pronto.

Modelos de IA erram, e os pequenos erram mais. Confira o que for importante.

### 6. Encerre e remova o pendrive

Clique em **Encerrar**, embaixo à esquerda. Quando aparecer **Pandora encerrada**, feche a janela e remova o pendrive. Se a barra lateral estiver escondida, abra-a pelo ícone no canto superior esquerdo.

**Fechou a janela sem querer?** Abra o `Pandora.exe` de novo. O programa espera uns 20 segundos antes de se encerrar sozinho, e dentro desse prazo o chat volta na hora.

Da próxima vez, em qualquer computador, bastam os passos 4 a 6.

## O que há na tela

| Na tela | O que faz |
|---|---|
| Nome do modelo, no topo | troca de modelo |
| **Resumir um texto**, **Escrever um e-mail**, **Explicar um assunto**, **Ajudar com código** | começam a mensagem para você |
| **Nova conversa** | começa outra conversa |
| **Buscar pelo título** | filtra as conversas salvas |
| **⋯** ao lado de uma conversa | **Renomear** ou **Apagar**; para apagar, clique de novo em **Apagar de vez?** |
| **Raciocinar** | o modelo pensa antes de responder; ajuda em perguntas difíceis e demora mais |
| Botão de enviar, durante a resposta | interrompe; a tecla **Esc** faz o mesmo |
| Ícones sob a resposta | copiam o texto ou geram outra resposta |
| Lápis sob a sua última pergunta | edita e envia de novo |
| **Modelos e computador** | mostra o que o PC tem, os modelos e os ajustes |
| **English** | passa a tela para o inglês; para voltar, clique em **Português**, no mesmo lugar |
| **Encerrar** | fecha a Pandora e o motor |

O botão do idioma muda só a tela. A IA responde na língua em que você escrever.

Alguns ícones só aparecem quando você passa o mouse sobre a conversa ou a pergunta.

Ao gerar outra resposta, use as setas sob ela para ver as anteriores. Elas somem quando você envia a próxima mensagem ou fecha a janela; fica salva a que estiver na tela. Editar uma pergunta substitui a pergunta e a resposta.

## Modelos

### Trocar

Clique no nome do modelo, no topo, e escolha outro. A Pandora lembra a escolha de cada computador: num PC pode ser um modelo grande, em outro um pequeno.

### Adicionar

1. Baixe um arquivo `.gguf`. O [Hugging Face](https://huggingface.co/models?library=gguf) tem milhares: na página do modelo, abra **Files and versions** e clique na seta de baixar ao lado do arquivo. Em **Modelos e computador**, a Pandora também pode indicar um que combine com o seu PC.
2. Copie o arquivo para a pasta `modelos`. Em **Modelos e computador**, o botão **Abrir pasta de modelos** leva até ela.
3. Clique no nome do modelo, no topo. O novo aparece na lista.

Para usar um modelo que está no computador, sem copiar, clique no arquivo com o botão direito e escolha **Copiar como caminho** (no Windows 10, segure **Shift** ao clicar). Cole no campo do fim da janela **Modelos e computador** e clique no botão **Carregar** ao lado dele.

- **Qual versão baixar:** na dúvida, a que tem `Q4_K_M` no nome. É um bom equilíbrio entre tamanho e qualidade.
- **Que tamanho escolher:** o número com B no nome (2B, 4B, 9B) indica o tamanho do modelo. Os maiores costumam responder melhor e pedem mais memória. O arquivo precisa caber, com folga, na memória da placa de vídeo, na RAM livre ou nas duas somadas. Se não couber, o modelo é lido do disco enquanto responde: funciona, mas é bem lento.
- **Modelos divididos em partes** (`-00001-of-00003`): copie todas para a mesma pasta.
- **Arquivos de 4 GB ou mais** não cabem num pendrive em FAT32. Se o seu for FAT32, formate em exFAT antes; isso apaga tudo que está nele.

### Como a sugestão funciona

A Pandora lê a memória livre, as placas de vídeo e o cabeçalho de cada modelo, e estima a velocidade. Sugere o maior modelo que ainda responda em ritmo confortável de leitura, cerca de 15 tokens (pedaços de palavra) por segundo. Nada é bloqueado: se o carregamento falhar, ela tenta de novo só com o processador antes de mostrar o erro.

A placa integrada ao processador não é usada no automático. Na Intel UHD testada, ela foi quase 4 vezes mais lenta que o próprio processador.

### Ajustes de carregamento

Ficam em **Modelos e computador**. Clique em **Ajustes de carregamento** para abrir. Valem para o próximo modelo que você carregar.

| Ajuste | Para que serve |
|---|---|
| **Contexto (tokens)** | quanto da conversa o modelo enxerga. Vazio é automático: 16.384 ou 8.192. Aumentar gasta mais memória |
| **Processamento** | **Automático**; **Placa de vídeo, inclusive integrada**; ou **Só o processador** |
| **Opções extras do llama-server** | para quem conhece o llama.cpp, por exemplo `--temp 0.7` |

## Suas conversas

São salvas sozinhas ao fim de cada resposta, na pasta `dados\conversas`, ao lado do `Pandora.exe`. Cada uma é um arquivo JSON que qualquer editor de texto abre. O raciocínio do modelo não é guardado, só a resposta.

- **Backup:** copie a pasta `dados`.
- **Apagar todas as conversas:** feche a Pandora e apague a pasta `dados\conversas`.
- **Remover a Pandora:** feche-a e apague a pasta `Pandora` inteira. Isso apaga também as conversas e os modelos.
- **Levar para outro pendrive:** copie a pasta `Pandora` inteira. Deixe de fora a `dados` se não quiser levar as conversas.

> [!IMPORTANT]
> As conversas não têm senha nem criptografia. Se isso importar, proteja o pendrive inteiro, por exemplo com o BitLocker To Go. Para ativá-lo é preciso um Windows Pro; o Home não oferece.

## Atualizar

1. Feche a Pandora em **Encerrar**.
2. Baixe o `Pandora-windows-x64.zip` da [versão nova](https://github.com/Black-Ghost-Corp/pandora/releases/latest) e extraia no mesmo lugar, como no passo 2.
3. Quando o Windows perguntar, escolha **Substituir os arquivos no destino**.

Os seus modelos e conversas continuam lá.

## Privacidade

**O que a Pandora faz:**

- Ela e o motor não acessam a internet. O programa é compilado sem suporte a HTTPS e só se conecta ao próprio computador (`127.0.0.1`); o motor roda com `--offline`.
- O chat só atende neste computador e exige uma chave sorteada a cada abertura. Outros sites abertos no navegador não conseguem usá-lo.
- A página não carrega nada de fora. Links escritos pelo modelo aparecem como texto, sem clique.
- O corretor, as sugestões de escrita e o tradutor do navegador ficam desligados na página, porque alguns enviam o texto dela para a internet. A página também é feita para que o preenchimento automático do Edge e do Chrome não faça consultas sobre ela.
- No Edge, no Chrome, no Brave e no Firefox, o chat abre em janela privada, sem histórico. Sem nenhum deles, abre no navegador padrão, em janela comum.

**O que ela não controla:**

- **O navegador é um programa à parte** e pode se conectar por conta própria ao fabricante, por exemplo para se atualizar. Para não haver tráfego nenhum, desligue a rede: a Pandora funciona igual.
- O link **Ver a página para baixar** abre o Hugging Face, quando você clica.
- Um computador infectado pode ver a tela, o teclado e a memória.
- O Windows pode guardar rastros de que o programa foi aberto e gravar parte da memória no disco.

## Problemas comuns

| O que aparece | O que fazer |
|---|---|
| O Windows não oferece **Executar assim mesmo** | O Controle Inteligente de Aplicativos está ligado, e a Pandora não abre nesse PC. Use outro. |
| **Não encontrei o motor** | Você deve ter aberto a Pandora de dentro do ZIP. Extraia antes, como no [passo 2](#2-extraia-no-pendrive). Se copiou à mão, copie também a pasta `runtime`. |
| **Falta colocar um modelo** | Copie um arquivo `.gguf` para a pasta `modelos`, como no [passo 3](#3-baixe-um-modelo). Depois, clique em **Escolher modelo**, no topo, e escolha o que você copiou. |
| **O carregamento normal falhou, então estou usando o modo compatível** | Em geral, faltou memória na placa de vídeo ou no computador. Funciona, mas devagar. Feche jogos e programas pesados, veja se o disco C: não está cheio e clique em **Recarregar**, ao lado do modelo, em **Modelos e computador**. Se continuar, diminua o contexto ali e recarregue. |
| **Este modelo não abriu, nem no modo compatível** | Diminua o contexto em **Modelos e computador** ou escolha um modelo menor. Se o arquivo veio de um download, ele pode estar incompleto: baixe de novo. |
| **O modelo parou de funcionar** | Clique no nome dele, no topo, para carregar de novo. |
| **A conversa passou do contexto deste modelo** | Encurte o texto, comece outra conversa ou aumente o contexto. |
| As respostas saem devagar | Use um modelo menor. Feche jogos e programas pesados e ligue o notebook na tomada. |
| **Esta conversa não foi salva** | Veja se o pendrive está cheio, solto ou protegido contra gravação. |
| **Esta aba não está ligada ao pendrive** | Feche a aba e abra pelo `Pandora.exe`. O endereço não funciona sozinho. |
| **A Pandora foi fechada** | Abra o `Pandora.exe` de novo. |
| O Windows diz que o pendrive está em uso | Clique em **Encerrar** e feche a pasta do pendrive no Explorador. |
| A janela não termina de abrir, ou todas param de responder | Há janelas demais da Pandora abertas; o navegador aceita umas cinco. Feche as que sobram. |

## Limites conhecidos

- A tela existe só em português e inglês.
- As velocidades são estimativas, calibradas em um só computador (RTX 3050 Laptop de 6 GB, i7-13650HX).
- Não foi testada em placas AMD e Intel Arc, em PCs sem placa de vídeo nem no Windows 10.
- Com um jogo ou outro programa pesado de vídeo aberto, o Windows informa mais memória de vídeo livre do que existe de fato. O carregamento na placa pode falhar, e a Pandora passa a usar só o processador.
- Ainda não aceita imagens nem arquivos: só texto.

## Montar pelo código

A maioria das pessoas não precisa disto: a [versão pronta](#passo-a-passo) é o mesmo programa.

1. Instale primeiro o [Visual Studio 2022 ou mais novo](https://visualstudio.microsoft.com/pt-br/downloads/). A edição Community ou as Ferramentas de Build servem. Marque **Desenvolvimento para desktop com C++**. Se você já tem o 2022, atualize-o: precisa ser a versão 17.10 ou posterior.
2. Depois, instale o [Rust](https://rustup.rs). Abra o instalador e tecle **Enter** para aceitar o padrão.
3. Baixe este projeto (**Code**, depois **Download ZIP**) e extraia numa pasta de caminho curto, como `C:\projeto`.
4. Entre nas pastas até ver a pasta `scripts`, clique com o botão direito num espaço vazio e escolha **Abrir no Terminal**. No Windows 10, segure **Shift** ao clicar e escolha **Abrir janela do PowerShell aqui**. Depois rode:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\montar.ps1 -Destino E:\Pandora -BaixarModelo
```

O script compila a Pandora, baixa o motor e os dois modelos (4 GB no total), confere cada download e copia tudo. O download não mostra uma barra de progresso; espere aparecer **Pronto**. Ele não formata o pendrive nem mexe nos seus outros arquivos.

| Para | Troque o final do comando por |
|---|---|
| Atualizar só a Pandora e o motor | `-Destino E:\Pandora` |
| Levar um modelo que você já tem | `-Destino E:\Pandora -Modelo "C:\caminho\modelo.gguf"` |
| Montar numa pasta do computador | `-Destino C:\Pandora -BaixarModelo` |

| O que aparece | O que fazer |
|---|---|
| O argumento **scripts\montar.ps1** não existe | O terminal está em outra pasta. Abra-o onde está a pasta `scripts`. |
| **Não encontrei o Rust** | Instale o Rust e abra um terminal novo. |
| **A compilação falhou** | Confira se o Visual Studio tem o **Desenvolvimento para desktop com C++**. Se a mensagem falar de caminho longo, rode antes `$env:CARGO_TARGET_DIR = 'C:\t'`. |
| **A Pandora está aberta nesse destino** | Clique em **Encerrar** e rode o script de novo. |
| **Não há espaço livre suficiente no destino** | Libere espaço ou use um pendrive maior. |

## Desenvolver

```powershell
cargo test
```

```powershell
cargo run -- --raiz E:\Pandora --sem-navegador
```

| Opção do `Pandora.exe` | O que faz |
|---|---|
| `--raiz <pasta>` | usa os modelos, o motor e as conversas de outra pasta |
| `--sem-navegador` | mostra o endereço no terminal em vez de abrir a janela; o programa só se encerra sozinho depois que alguém abrir e fechar o chat |

O código também compila para Linux, base de um futuro modo de boot.

| Arquivo | Papel |
|---|---|
| `src/main.rs` | Abre, junta as partes e encerra |
| `src/hardware.rs` | Detecta processador, memória e placas |
| `src/gguf.rs` | Lê o cabeçalho dos modelos |
| `src/modelos.rs` | Lista, avalia e sugere |
| `src/motor.rs` | Liga, troca e vigia o llama-server |
| `src/conversas.rs` | Salva, lista e apaga conversas |
| `src/http.rs` | Servidor HTTP mínimo, só para a página local |
| `src/web.rs` | Rotas, chave e repasse do chat |
| `src/idioma.rs` | Português ou inglês |
| `src/plataforma.rs` | O que depende do Windows ou do Linux |
| `ui/` | Interface, sem dependências; `markdown.js` formata as respostas e `idioma.js` tem os textos em inglês |
| `scripts/montar.ps1` | Monta e atualiza uma pasta da Pandora |
| `licencas/` | Licenças de terceiros, copiadas junto com o programa |

**Mudar os textos da tela:** no código, cada frase aparece em português, dentro de `frase('...')`, e a versão em inglês fica em `ui/idioma.js`. As mensagens do programa em si têm as duas versões lado a lado, em `frase!`. O `cargo test` falha se uma frase da página estiver sem inglês.

**Mudar os modelos indicados para baixar:** copie o `catalogo.json` para o lado do `Pandora.exe` e edite. Cada item precisa de `nome`, `arquivo`, `tamanho` (em bytes), `parametros_b` (bilhões de parâmetros), `licenca` e `pagina`; `ativos_b` é opcional, para modelos MoE. Se o arquivo tiver um erro, vale a lista embutida.

## Contribuir

Relatos de erro, ideias e pull requests são bem-vindos: abra uma [issue](https://github.com/Black-Ghost-Corp/pandora/issues), em português ou inglês. Relatos de computadores com placa AMD ou Intel Arc, ou sem placa de vídeo, ajudam muito.

## Licença

[Apache 2.0](LICENSE). Ao redistribuir, mantenha também o arquivo [NOTICE](NOTICE).

O que vem de terceiros continua com a própria licença:

| O quê | Licença | Texto |
|---|---|---|
| Fontes IBM Plex | OFL 1.1 | `ui/fonts/OFL.txt` |
| Bibliotecas Rust | MIT, Apache 2.0 e ISC | `licencas/bibliotecas-rust.txt` |
| llama.cpp | MIT | `licencas/llama.cpp.txt` |
| Bibliotecas dentro do llama.cpp | várias, quase todas permissivas; o glslang inclui um trecho gerado pelo Bison, em GPL 3 com a exceção que permite este uso | `licencas/motor-bibliotecas.txt` |
| Interface web embutida no llama.cpp, que a Pandora não usa | várias; o logotipo é CC BY-NC, com permissão de redistribuição | `licencas/motor-interface.txt` |
| DLLs do Visual C++, da Microsoft | termos da Microsoft | `licencas/visual-c++.txt` |
| Modelos Qwen3.5 | Apache 2.0 | `licencas/modelos-qwen.txt` |
| Robô, no ícone do programa e na imagem do topo | CC BY 3.0 | crédito abaixo |

O motor e as DLLs do Visual C++ estão na versão pronta, não neste repositório. Os modelos não estão em nenhum dos dois: é você quem baixa. Outros modelos têm a própria licença, mostrada na lista.

Ícone: retro-futurism robot by Olena Panasovska from <a href="https://thenounproject.com/browse/icons/term/retro-futurism-robot/" target="_blank" title="retro-futurism robot Icons">Noun Project</a> (<a href="https://creativecommons.org/licenses/by/3.0/">CC BY 3.0</a>). Na imagem do topo, a cor e a espessura do traço foram alteradas; o ícone do programa usa só a cabeça, redesenhada.
