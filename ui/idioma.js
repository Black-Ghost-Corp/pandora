'use strict';

/**
 * A frase em português é a chave: quem lê o código vê o texto da tela, e o inglês
 * fica aqui, uma por linha. `cargo test` acusa frase sem inglês e inglês sem uso.
 * As mensagens do programa em si ficam no Rust, em `frase!`.
 */
const INGLES = {
  // O botão mostra a outra língua, no nome que ela dá a si mesma.
  'English': 'Português',
  'Switch to English': 'Mudar para português',

  // Barra lateral e topo
  'Conversas': 'Chats',
  'Fechar barra lateral': 'Close sidebar',
  'Abrir barra lateral': 'Open sidebar',
  'Nova conversa': 'New chat',
  'Buscar pelo título': 'Search by title',
  'Buscar conversas pelo título': 'Search chats by title',
  'Conversas salvas': 'Saved chats',
  'Modelos e computador': 'Models and computer',
  'Encerrar': 'Quit',
  'Trocar modelo': 'Switch model',
  'Conectando': 'Connecting',
  'Escolher modelo': 'Choose a model',
  'Carregando modelo': 'Loading model',
  'carregando {pct}%': 'loading {pct}%',
  'carregando há {s} s': 'loading for {s} s',
  'faltam {n} s': '{n} s left',
  'falta {n} min': '{n} min left',
  'faltam {n} min': '{n} min left',
  'parou': 'stopped',
  'não abriu': 'did not open',
  'Desconectado': 'Disconnected',

  // Primeira tela
  'No que posso ajudar?': 'How can I help?',
  'Falta colocar um modelo': 'Add a model to get started',
  'Copie um arquivo .gguf para o pendrive e comece a conversar.': 'Copy a .gguf file to the USB stick and start chatting.',
  'Ver qual combina com este computador': 'See which one suits this computer',
  'Carregando o {nome}. Em pendrives lentos isso pode levar alguns minutos.': 'Loading {nome}. On slow USB sticks this can take a few minutes.',
  'Sugeri o {nome} para este computador.': 'I suggested {nome} for this computer.',
  'Usando o {nome}, escolhido por você.': 'Using {nome}, which you chose.',
  'Usar a sugestão, {nome}': 'Switch to the suggested {nome}',
  'Resumir um texto': 'Summarize a text',
  'Escrever um e-mail': 'Write an email',
  'Explicar um assunto': 'Explain a topic',
  'Ajudar com código': 'Help with code',
  'Resuma em poucos tópicos o texto abaixo:': 'Summarize the text below in a few bullet points:',
  'Escreva um e-mail curto e educado para': 'Write a short, polite email to',
  'Explique de um jeito simples': 'Explain in simple terms:',
  'Me ajude com este código:': 'Help me with this code:',

  // Caixa de mensagem
  'Mensagem': 'Message',
  'Escreva sua mensagem': 'Write your message',
  'Carregando, já pode escrever': 'Loading. You can start typing',
  'Raciocinar': 'Think',
  'O modelo pensa antes de responder. Demora mais.': 'The model thinks before answering. It takes longer.',
  'Enviar': 'Send',
  'Enviar (Enter)': 'Send (Enter)',
  'Parar': 'Stop',
  'Parar (Esc)': 'Stop (Esc)',

  // Conversa
  'Você': 'You',
  'Ir para o fim da conversa': 'Go to the end of the chat',
  'Ir para o fim': 'Go to the end',
  'Lendo sua mensagem': 'Reading your message',
  'Pensando na resposta': 'Working on the answer',
  'Raciocinando': 'Thinking',
  'Raciocinou por {s} s': 'Thought for {s} s',
  'Copiar mensagem': 'Copy message',
  'Editar mensagem': 'Edit message',
  'Cancelar': 'Cancel',
  'Copiar resposta': 'Copy answer',
  'Copiar código': 'Copy code',
  'código': 'code',
  'Copiado': 'Copied',
  'Gerar outra resposta': 'Generate another answer',
  'Resposta anterior': 'Previous answer',
  'Próxima resposta': 'Next answer',
  '{n} de {total}': '{n} of {total}',
  '{n} tokens, {ritmo} por segundo': '{n} tokens, {ritmo} per second',
  'Resposta interrompida': 'Answer stopped',
  'Resposta pronta': 'Answer ready',

  // Conversas salvas
  'Hoje': 'Today',
  'Ontem': 'Yesterday',
  'Últimos 7 dias': 'Last 7 days',
  'Últimos 30 dias': 'Last 30 days',
  'Danificadas': 'Damaged',
  'Conversa danificada': 'Damaged chat',
  'Suas conversas aparecem aqui.': 'Your chats appear here.',
  'Nenhuma conversa com esse título.': 'No chats with that title.',
  'Opções de {titulo}': 'Options for {titulo}',
  'Renomear': 'Rename',
  'Novo título': 'New title',
  'Apagar': 'Delete',
  'Apagar de vez?': 'Delete for good?',

  // Modelos e computador
  'Adicionar ou ajustar modelos': 'Add or adjust models',
  'Fechar': 'Close',
  'Processador desconhecido': 'Unknown processor',
  'sem placa de vídeo compatível': 'no compatible graphics card',
  'Memória da placa': 'Graphics card memory',
  'Sugerido': 'Suggested',
  'Nenhum modelo no pendrive ainda.': 'No models on the USB stick yet.',
  'Vai abrir com os seus ajustes de carregamento.': 'Will open with your model settings.',
  'Cabe inteiro na placa de vídeo': 'Fits entirely on the graphics card',
  'Divide entre a placa e a RAM': 'Uses both the graphics card and RAM',
  'Roda no processador': 'Runs on the processor',
  'É maior que a memória livre, então lê do disco': 'Does not fit in the free memory, so it reads from the disk',
  'e deve responder rápido.': 'and should answer quickly.',
  'e deve responder em bom ritmo.': 'and should answer at a good pace.',
  'e deve responder devagar.': 'and will probably answer slowly.',
  'e deve responder bem devagar.': 'and will probably answer very slowly.',
  'Parece incompleto: falta uma parte ou o arquivo não pôde ser lido.': 'Looks incomplete: a part is missing or the file could not be read.',
  'Está rodando só no processador.': 'Running on the processor only.',
  'Está rodando na placa de vídeo.': 'Running on the graphics card.',
  'Está rodando com {na} de {total} camadas na placa de vídeo.': 'Running with {na} of {total} layers on the graphics card.',
  'Contexto {n} tokens.': 'Context: {n} tokens.',
  'Contexto {n} de até {max} tokens.': 'Context: {n} of up to {max} tokens.',
  'Parece ser um modelo de busca, não de conversa.': 'Looks like a search model, not a chat model.',
  'Licença {nome}.': 'License: {nome}.',
  'Fora do pendrive.': 'Not on the USB stick.',
  'Carregar': 'Load',
  'Recarregar': 'Reload',
  'Recomeçar': 'Restart',
  'A sugestão é só uma dica. Você pode carregar qualquer modelo, mesmo os que não cabem bem.': 'The suggestion is only a hint. You can load any model, even ones that do not fit well.',
  'Ajustes de carregamento': 'Model settings',
  'Contexto (tokens)': 'Context (tokens)',
  'automático': 'automatic',
  'Processamento': 'Processing',
  'Automático': 'Automatic',
  'Placa de vídeo, inclusive integrada': 'Graphics card, including integrated graphics',
  'Só o processador': 'Processor only',
  'Opções extras do llama-server': 'Extra llama-server options',
  'Valem para o próximo modelo que você carregar.': 'They apply to the next model you load.',
  'Colocar outro modelo': 'Add another model',
  'Copie qualquer arquivo': 'Copy any',
  'para a pasta de modelos. Ele aparece aqui em seguida.': 'file to the models folder. It then shows up here.',
  'Abrir pasta de modelos': 'Open models folder',
  'Atualizar lista': 'Refresh list',
  'Caminho de um arquivo gguf neste computador': 'Path to a gguf file on this computer',
  'Ou cole o caminho de um .gguf deste computador': 'Or paste the path to a .gguf on this computer',
  '{tamanho} livres no disco do programa.': '{tamanho} free on the drive where Pandora is.',
  'Está em FAT32, que não aceita arquivos acima de 4 GB; para modelos maiores, use exFAT.': 'The drive is formatted as FAT32, which does not accept files over 4 GB; for larger models, use exFAT.',
  'Para este computador, uma boa escolha é o {nome} ({tamanho}).': 'For this computer, a good choice is {nome} ({tamanho}).',
  'Este computador aguenta um modelo maior, o {nome} ({tamanho}).': 'This computer can handle a larger model, {nome} ({tamanho}).',
  'Neste computador, um modelo menor responde melhor: o {nome} ({tamanho}).': 'On this computer, a smaller model works better: {nome} ({tamanho}).',
  'Ver a página para baixar': 'See the download page',
  'O arquivo é {arquivo}. O link abre o Hugging Face e usa a internet; o programa em si nunca se conecta.': 'The file is {arquivo}. The link opens Hugging Face and uses the internet; the program itself never connects.',

  // Avisos
  'O navegador não deixou copiar. Selecione o texto e use Ctrl+C.': 'The browser did not allow copying. Select the text and press Ctrl+C.',
  'Esta aba não está ligada ao pendrive. Abra a Pandora pelo programa no pendrive.': 'This tab is not connected to the USB stick. Open Pandora.exe on the stick.',
  'A Pandora foi fechada. Abra de novo pelo pendrive para continuar.': 'Pandora was closed. Open it again from the USB stick to continue.',
  'O modelo parou de funcionar. Carregue de novo, clicando no nome dele no topo. O motor informou:': 'The model stopped working. Load it again by clicking its name at the top. The engine reported:',
  'Este modelo não abriu, nem no modo compatível. Tente um contexto menor em "Modelos e computador" ou escolha outro. O motor informou:': 'This model did not open, not even in compatibility mode. Try a smaller context in "Models and computer" or choose another model. The engine reported:',
  'O carregamento normal falhou, então estou usando o modo compatível: só o processador, mais lento.': 'Normal loading failed, so I am using compatibility mode: processor only, which is slower.',
  'Modelo pronto': 'Model ready',
  'O modelo não está pronto. Espere ele carregar ou escolha outro no topo.': 'The model is not ready. Wait for it to load or choose another one at the top.',
  'A conversa passou do contexto deste modelo, de {n} tokens. Encurte o texto, comece outra ou aumente o contexto em "Modelos e computador".': 'The chat is longer than this model can hold ({n} tokens of context). Shorten the text, start a new chat or increase the context in "Models and computer".',
  'A conversa chegou ao limite do contexto. Comece outra ou aumente o contexto em "Modelos e computador".': 'The chat reached the context limit. Start a new chat or increase the context in "Models and computer".',
  'A resposta parou antes do fim.': 'The answer was cut short.',
  'Não consegui responder. Detalhes:': 'Couldn\'t answer. Details:',
  'o modelo terminou sem escrever uma resposta': 'the model finished without writing an answer',
  'Não consegui carregar: {erro}.': 'Couldn\'t load it: {erro}.',
  'Não consegui abrir: {erro}.': 'Couldn\'t open it: {erro}.',
  'Não consegui renomear: {erro}.': 'Couldn\'t rename it: {erro}.',
  'Não consegui apagar: {erro}.': 'Couldn\'t delete it: {erro}.',
  'Esta conversa não foi salva: {erro}.': 'This chat was not saved: {erro}.',
  'Esta conversa foi mudada ou apagada em outra janela. Guardei a versão desta janela à parte.': 'This chat was changed or deleted in another window. I saved this window\'s version separately.',
  'Esta conversa não foi salva no pendrive e vai se perder. Continuar mesmo assim?': 'This chat was not saved to the USB stick and will be lost. Continue anyway?',
  'Pandora encerrada': 'Pandora has quit',
  'Já pode remover o pendrive com segurança e fechar esta janela.': 'You can now safely remove the USB stick and close this window.',
};

/** 'pt' ou 'en': a escolha salva no pendrive ou a língua do Windows. Vem na página. */
let idioma = document.documentElement.dataset.idioma;
const regiao = () => (idioma === 'en' ? 'en-US' : 'pt-BR');

/** A frase na língua atual, com os `{valores}` preenchidos. */
function frase(texto, valores = {}) {
  const dita = (idioma === 'en' && INGLES[texto]) || texto;
  return dita.replace(/\{(\w+)\}/g, (_, nome) => valores[nome]);
}

/** Textos e rótulos que já vêm no HTML, com o português de cada um. */
const fixos = [];
{
  const nos = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (nos.nextNode()) fixos.push(nos.currentNode);
  for (const rotulo of ['title', 'placeholder', 'aria-label']) {
    for (const e of document.querySelectorAll(`[${rotulo}]`)) fixos.push(e.getAttributeNode(rotulo));
  }
  fixos.forEach((no, i) => { fixos[i] = [no, no.nodeValue]; });
}

function traduzirPagina() {
  for (const [no, texto] of fixos) no.nodeValue = texto.replace(/\S(.*\S)?/s, (t) => frase(t));
  document.getElementById('idioma').lang = idioma === 'en' ? 'pt-BR' : 'en-US';
  document.documentElement.lang = regiao();
}

traduzirPagina();
delete document.documentElement.dataset.idioma; // a página já pode aparecer; ver app.css
