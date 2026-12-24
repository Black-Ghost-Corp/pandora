'use strict';

const $ = (id) => document.getElementById(id);
const GB = 1e9;

// Chave da sessão: chega depois do '#', some da barra de endereço em seguida.
if (location.hash.length > 1) {
  sessionStorage.setItem('chave', location.hash.slice(1));
  history.replaceState(null, '', location.pathname);
}
const chave = sessionStorage.getItem('chave') || '';

let estado = { fase: 'parado' };
let inventario = null;
let aberta = novaConversa();
let guardadas = [];
/** Conversas já abertas nesta janela, por id: valem mais que a cópia no disco. */
const emMemoria = new Map();
/** Avisa as outras janelas que uma conversa mudou no pendrive. */
const canal = new BroadcastChannel('conversas');
canal.onmessage = async ({ data: id }) => {
  const minha = aberta.id === id ? aberta : null;
  if (minha) {
    const r = await api('conversas/ler', { id });
    const nova = r.ok ? { id, ...await r.json() } : null;
    if (nova && nova.alterada === minha.alterada) {
      minha.titulo = nova.titulo; // só o nome mudou
    } else if (aberta === minha && !emCurso && !minha.pendente && !document.querySelector('.edicao') && (nova || r.status === 404)) {
      // O que só existe nesta janela fica: ao salvar, vira uma cópia à parte.
      if (nova) emMemoria.set(id, nova);
      else emMemoria.delete(id);
      mostrar(nova ?? novaConversa());
    }
  } else emMemoria.delete(id);
  listarGuardadas();
};
/** O que se sabe de uma resposta e não vai para o disco: raciocínio e velocidade. */
const detalhes = new WeakMap();
let rodada = Promise.resolve(); // termina quando a última resposta foi salva
let emCurso = null; // AbortController da resposta sendo escrita
let encerrada = false;

const estreita = matchMedia('(max-width: 52rem)');

/* ---------- Utilidades ---------- */

function api(caminho, corpo, opcoes = {}) {
  return fetch('/api/' + caminho, {
    method: corpo === undefined ? 'GET' : 'POST',
    headers: { 'X-Chave': chave },
    body: corpo === undefined ? undefined : JSON.stringify(corpo),
    ...opcoes,
  });
}

function el(tag, classe, texto) {
  const e = document.createElement(tag);
  if (classe) e.className = classe;
  if (texto !== undefined) e.textContent = texto;
  return e;
}

function icone(nome) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  const uso = document.createElementNS('http://www.w3.org/2000/svg', 'use');
  svg.setAttribute('class', 'i');
  svg.setAttribute('aria-hidden', 'true');
  uso.setAttribute('href', '#i-' + nome);
  svg.append(uso);
  return svg;
}

const trocarIcone = (botao, nome) => botao.querySelector('use').setAttribute('href', '#i-' + nome);

function botao(classe, texto, acao) {
  const b = el('button', classe, texto);
  b.type = 'button';
  b.onclick = acao;
  return b;
}

function botaoIcone(nome, rotulo, acao, classe = '') {
  const b = botao(`icone ${classe}`, undefined, acao);
  b.append(icone(nome));
  b.title = rotulo;
  b.setAttribute('aria-label', rotulo);
  return b;
}

function botaoCopiar(texto, rotulo, rico) {
  const b = botaoIcone('copiar', rotulo, async () => {
    try {
      if (rico) {
        const c = rico().cloneNode(true);
        c.querySelectorAll('.codigo-topo').forEach((t) => t.remove());
        // Fora daqui não vale o CSS que mostra as quebras de linha.
        const textos = document.createTreeWalker(c, NodeFilter.SHOW_TEXT);
        const partidos = [];
        while (textos.nextNode()) if (textos.currentNode.data.includes('\n') && !textos.currentNode.parentElement.closest('pre')) partidos.push(textos.currentNode);
        for (const t of partidos) t.replaceWith(...t.data.split('\n').flatMap((l, i) => (i ? [el('br'), l] : [l])));
        const parte = (tipo, t) => ({ [tipo]: new Blob([t], { type: tipo }) });
        await navigator.clipboard.write([new ClipboardItem({ ...parte('text/plain', texto()), ...parte('text/html', c.innerHTML) })]);
      } else await navigator.clipboard.writeText(texto());
    } catch {
      return avisar('O navegador não deixou copiar. Selecione o texto e use Ctrl+C.', null, true);
    }
    trocarIcone(b, 'certo');
    anunciar('Copiado');
    setTimeout(() => trocarIcone(b, 'copiar'), 1500);
  });
  return b;
}

const numero = (n, casas = 1) => n.toLocaleString('pt-BR', { maximumFractionDigits: casas });
const gb = (b) => numero(b / GB) + ' GB';
const gib = (b) => numero(b / 2 ** 30) + ' GB';
const anunciar = (texto) => { $('anuncio').textContent = texto; };

function avisar(texto, detalhe, leve) {
  const a = $('aviso');
  a.hidden = !texto;
  a.className = leve ? 'leve' : '';
  a.replaceChildren(texto || '');
  if (detalhe) a.append(el('code', '', detalhe));
}

/* ---------- Estado do motor ---------- */

async function acompanhar() {
  for (let falhas = 0; !encerrada; falhas++) {
    try {
      const r = await api('eventos');
      if (r.status === 401) {
        return avisar('Esta aba não está ligada ao pendrive. Abra a Pandora pelo programa no pendrive.');
      }
      falhas = 0;
      const leitor = r.body.pipeThrough(new TextDecoderStream()).getReader();
      let resto = '';
      for (;;) {
        const { done, value } = await leitor.read();
        if (done) break;
        const linhas = (resto + value).split('\n');
        resto = linhas.pop();
        for (const l of linhas) if (l) receber(JSON.parse(l));
      }
    } catch { /* o launcher fechou ou reiniciou */ }
    if (encerrada) return;
    if (falhas === 2) {
      receber({ fase: 'erro', nome: 'Desconectado' });
      avisar('A Pandora foi fechada. Abra de novo pelo pendrive para continuar.');
    }
    // Segue tentando: depois de o PC dormir, a ligação volta sozinha.
    await new Promise((ok) => setTimeout(ok, falhas < 2 ? 700 : 2000));
  }
}

/** Quanto falta para carregar, quando já dá para estimar. Importa em pendrives lentos. */
function restante({ progresso: p, segundos: s }) {
  if (!(p > 0.04 && p < 0.94 && s > 4)) return '';
  const falta = (s * (0.95 - p)) / p;
  return falta < 50 ? `faltam ${Math.ceil(falta / 10) * 10} s` : `${falta < 90 ? 'falta' : 'faltam'} ${Math.round(falta / 60)} min`;
}

function andamento(novo) {
  const pct = Math.round((novo.progresso || 0) * 100);
  // Modelo lido sob demanda não informa quanto já leu.
  if (pct < 2 && novo.segundos > 10) return `carregando há ${numero(novo.segundos, 0)} s`;
  const falta = restante(novo);
  return falta ? `${pct}%, ${falta}` : `carregando ${pct}%`;
}

function receber(novo) {
  const antes = estado;
  estado = novo;
  const caiu = novo.fase === 'erro' && novo.progresso === 1; // chegou a abrir e parou depois
  const pct = Math.round((novo.progresso || 0) * 100);
  $('barra').hidden = novo.fase !== 'carregando';
  $('barra').firstElementChild.style.width = pct + '%';
  $('barra').setAttribute('aria-valuenow', pct);
  $('modelo-nome').textContent = novo.nome ? nomeCurto(novo) : 'Escolher modelo';
  $('modelo-situacao').textContent = { carregando: andamento(novo), erro: !novo.id ? '' : caiu ? 'parou' : 'não abriu' }[novo.fase] || '';
  $('texto').placeholder = novo.fase === 'carregando' ? 'Carregando, já pode escrever' : 'Escreva sua mensagem';
  atualizarEnvio();

  if (novo.fase === antes.fase && novo.id === antes.id && novo.compativel === antes.compativel) return;
  if (caiu) {
    avisar('O modelo parou de funcionar. Carregue de novo, clicando no nome dele no topo. O motor informou:', novo.detalhe);
  } else if (novo.fase === 'erro' && novo.id) {
    avisar('Este modelo não abriu, nem no modo compatível. Tente um contexto menor em "Modelos e computador" ou escolha outro. O motor informou:', novo.detalhe);
  } else if (novo.compativel) {
    avisar('O carregamento normal falhou, então estou usando o modo compatível: só o processador, mais lento.', null, true);
  } else {
    avisar(null);
  }
  if (novo.fase === 'pronto') anunciar('Modelo pronto');
  desenharBoasVindas();
  desenharModelos();
}

/* ---------- Este computador e os modelos ---------- */

async function carregarInventario() {
  const r = await api('inventario');
  if (!r.ok) return;
  const novo = await r.json();
  // Só na primeira vez: depois, os campos são do usuário.
  const e = !inventario && novo.escolha;
  inventario = novo;
  if (e) {
    $('contexto').value = e.contexto || '';
    $('processamento').value = e.processamento;
    $('extras').value = e.extras;
  }
  if (estado.nome) $('modelo-nome').textContent = nomeCurto(estado);
  desenharBoasVindas();
  desenharModelos();
}

/** "Qwen3.5-4B-Q4_K_M" vira "Qwen3.5 4B", a menos que dois fiquem iguais. */
function nomeCurto(m) {
  const curto = (n) => n.replace(/[-_.](UD[-_])?(I?Q\d\w*|BF16|F16|F32)$/i, '').replace(/[-_]+/g, ' ').trim() || n;
  const meu = curto(m.nome);
  const iguais = inventario?.modelos.filter((o) => curto(o.nome) === meu) ?? [];
  return iguais.length > 1 ? m.nome : meu;
}

const placas = () => inventario.hardware.gpus.filter((g) => g.dedicada);
const vramTotal = () => placas().reduce((s, g) => s + g.vram_total, 0);
const ativo = (m) => m.id === estado.id && (estado.fase === 'pronto' || estado.fase === 'carregando');

/** Memória do PC em escala, preenchida com o que o modelo vai ocupar. */
function regua(ajuste) {
  const { ram_total: ram } = inventario.hardware;
  const vram = vramTotal();
  const partes = [];
  if (vram) partes.push(['vram', vram, ajuste.na_gpu]);
  partes.push(['ram', ram, ajuste.na_ram]);
  if (ajuste.sobra) partes.push(['fora', ajuste.sobra, ajuste.sobra]);
  const r = el('div', 'regua');
  r.setAttribute('aria-hidden', 'true');
  r.style.gridTemplateColumns = partes.map(([, total]) => `minmax(4px, ${total / GB}fr)`).join(' ');
  for (const [tipo, total, uso] of partes) {
    const s = el('span', tipo);
    const i = el('i');
    i.style.width = Math.min(uso / total, 1) * 100 + '%';
    s.append(i);
    r.append(s);
  }
  return r;
}

function ritmo(a) {
  const como = a.tokens_s >= 30 ? 'rápido' : a.tokens_s >= 15 ? 'em bom ritmo' : a.tokens_s >= 5 ? 'devagar' : 'bem devagar';
  return 'e deve responder ' + como;
}

function explicar(a) {
  return {
    gpu: 'Cabe inteiro na placa de vídeo',
    dividido: 'Divide entre a placa e a RAM',
    ram: 'Roda no processador',
    excede: 'É maior que a memória livre, então lê do disco',
  }[a.onde] + ` ${ritmo(a)}.`;
}

/** Depois de carregado, vale onde o modelo ficou de fato, não a estimativa. */
function situacao(m) {
  if (m.id !== estado.id || estado.fase !== 'pronto' || !estado.camadas) {
    return m.completo ? explicar(m.ajuste) : 'Parece incompleto: falta uma parte ou o arquivo não pôde ser lido.';
  }
  const [na, total] = estado.camadas;
  if (na === 0) return 'Está rodando só no processador.';
  return na >= total ? 'Está rodando na placa de vídeo.' : `Está rodando com ${na} de ${total} camadas na placa de vídeo.`;
}

function desenharBoasVindas() {
  document.body.classList.toggle('vazia', !aberta.mensagens.length);
  if (!inventario) return;
  const { modelos, sugerido } = inventario;
  const atual = modelos.find((m) => m.id === estado.id);
  const dica = modelos.find((m) => m.id === sugerido);
  $('saudacao').textContent = modelos.length ? 'No que posso ajudar?' : 'Falta colocar um modelo';
  $('ideias').hidden = !modelos.length;

  const p = $('apresenta');
  if (!modelos.length) {
    p.replaceChildren('Copie um arquivo .gguf para o pendrive e comece a conversar. ', botao('', 'Ver qual combina com este computador', abrirModelos));
  } else if (!atual || estado.fase === 'erro') {
    p.replaceChildren();
  } else if (estado.fase === 'carregando') {
    p.replaceChildren(`Carregando o ${nomeCurto(atual)}. Em pendrives lentos isso pode levar alguns minutos.`);
  } else if (!dica || atual.id === dica.id) {
    p.replaceChildren(`Sugeri o ${nomeCurto(atual)} para este computador. ${situacao(atual)}`);
  } else {
    p.replaceChildren(`Usando o ${nomeCurto(atual)}, escolhido por você. `, botao('', `Usar a sugestão, ${nomeCurto(dica)}`, () => escolher(dica.id)));
  }
}

function desenharModelos() {
  if (!inventario) return;
  const { hardware: h, modelos, sugerido, baixar, catalogo, disco } = inventario;
  const selo = (m) => (m.id === sugerido ? [el('span', 'selo', 'Sugerido')] : []);

  // Menu rápido, no topo.
  const focado = $('menu-lista').contains(document.activeElement) && document.activeElement.title;
  $('menu-lista').replaceChildren(...(modelos.length ? modelos.map((m) => {
    const b = botao('opcao', undefined, () => {
      $('menu-modelos').hidePopover();
      if (!ativo(m)) escolher(m.id);
    });
    const texto = el('span', '', nomeCurto(m));
    texto.append(...selo(m), el('span', 'fraco', comAjustes() && !ativo(m) && m.completo ? 'Vai abrir com os seus ajustes de carregamento.' : situacao(m)));
    b.title = m.nome;
    b.append(texto);
    if (ativo(m)) {
      b.append(icone('certo'));
      b.setAttribute('aria-current', 'true');
    }
    return b;
  }) : [el('p', 'fraco', 'Nenhum modelo no pendrive ainda.')]));
  if (focado) [...$('menu-lista').children].find((b) => b.title === focado)?.focus();

  // Janela completa.
  const video = h.gpus.length ? h.gpus.map((g) => g.nome).join(' e ') : 'sem placa de vídeo compatível';
  $('resumo').textContent = `${h.cpu}, ${video}.`;
  const memoria = (tipo, nome, valor) => {
    const s = el('span', tipo, nome + ' ');
    s.append(el('b', '', valor));
    return s;
  };
  $('legenda').replaceChildren(
    ...(vramTotal() ? [memoria('vram', 'Memória da placa', gib(vramTotal()))] : []),
    memoria('ram', 'RAM', gib(h.ram_total)),
  );
  $('lista').replaceChildren(...modelos.map((m) => {
    const li = el('li');
    const nome = el('div', 'nome', m.nome);
    nome.append(...selo(m));
    const b = botao('', ativo(m) ? (estado.fase === 'pronto' ? 'Recarregar' : 'Recomeçar') : 'Carregar', () => escolher(m.id));
    b.setAttribute('aria-label', `${b.textContent} ${m.nome}`);
    const partes = [situacao(m), gb(m.tamanho) + '.', `Contexto ${numero(ativo(m) ? estado.contexto : m.contexto, 0)}` + (m.contexto_max ? ` de até ${numero(m.contexto_max, 0)} tokens.` : ' tokens.')];
    if (!m.conversa) partes.push('Parece ser um modelo de busca, não de conversa.');
    if (m.licenca) partes.push(`Licença ${m.licenca}.`);
    if (m.externo) partes.push('Fora do pendrive.');
    li.append(nome, b, regua(m.ajuste), el('div', 'fraco', partes.join(' ')));
    return li;
  }));

  const formato = disco.formato === 'FAT32' ? ' Está em FAT32, que não aceita arquivos acima de 4 GB; para modelos maiores, use exFAT.' : '';
  $('disco').textContent = `${gb(disco.livre)} livres no disco do programa.${formato}`;

  const caixa = $('baixar');
  caixa.replaceChildren();
  const alvo = baixar || (modelos.length ? null : catalogo[0]);
  if (alvo) {
    const base = modelos.find((m) => m.id === sugerido);
    const frase = !base ? 'Para este computador, uma boa escolha é o'
      : alvo.parametros_b > base.parametros_b ? 'Este computador aguenta um modelo maior, o'
      : 'Neste computador, um modelo menor responde melhor: o';
    const p = el('p', '', `${frase} ${alvo.nome} (${gb(alvo.tamanho)}). `);
    const a = el('a', '', 'Ver a página para baixar');
    a.href = alvo.pagina;
    a.target = '_blank';
    a.rel = 'noreferrer noopener';
    p.append(a);
    caixa.append(p, el('p', 'fraco', `O arquivo é ${alvo.arquivo}. O link abre o Hugging Face e usa a internet; o programa em si nunca se conecta.`));
  }
}

const comAjustes = () => !!($('contexto').value || $('extras').value.trim()) || $('processamento').value !== 'auto';

function abrirModelos() {
  if (comAjustes()) $('ajustes').open = true;
  $('modelos').showModal();
  carregarInventario();
}

async function escolher(modelo) {
  const r = await api('carregar', {
    modelo,
    contexto: Number($('contexto').value.replace(/\D/g, '')) || null, // aceita "32.768"
    processamento: $('processamento').value,
    extras: $('extras').value,
  });
  if (!r.ok) avisar(`Não consegui carregar: ${(await r.json()).erro}.`);
  $('modelos').close();
  await carregarInventario();
  return r.ok;
}

/* ---------- Mensagens ---------- */

const doMotor = (e) => (e.type === 'exceed_context_size_error'
  ? `A conversa passou do contexto deste modelo, de ${numero(estado.contexto, 0)} tokens. Encurte o texto, comece outra ou aumente o contexto em "Modelos e computador".`
  : e.message);

function novaConversa() {
  return { id: null, titulo: '', modelo: null, alterada: 0, mensagens: [] };
}

function mostrar(c) {
  navegacao++;
  emCurso?.abort();
  emCurso = null;
  aberta = c;
  atualizarEnvio();
  desenharConversa();
  desenharGuardadas();
  irParaOFim();
}

function desenharConversa() {
  const focado = $('conversa').contains(document.activeElement);
  desenharBoasVindas();
  $('conversa').replaceChildren(...aberta.mensagens.map((m, i) => (m.role === 'user' ? falaMinha(m, i) : falaIA(m, i))));
  if (focado) $('texto').focus();
}

function falaMinha(m, i) {
  const fala = el('div', 'fala eu');
  fala.role = 'article';
  fala.ariaLabel = 'Você';
  const acoes = el('div', 'acoes');
  acoes.append(botaoCopiar(() => m.content, 'Copiar mensagem'));
  // Só a última pergunta: editar uma antiga apagaria tudo que veio depois.
  if (i >= aberta.mensagens.length - 2) {
    acoes.append(botaoIcone('editar', 'Editar mensagem', () => editar(fala, m, i), 'so-parado'));
  }
  fala.append(el('div', 'balao', m.content), acoes);
  return fala;
}

function falaIA(m, i) {
  const { raciocinio, segundos, tempos, cortada, abertoAntes } = detalhes.get(m) ?? {};
  const fala = el('div', 'fala ia');
  fala.role = 'article';
  fala.ariaLabel = 'Pandora';
  if (raciocinio) {
    fala.append(blocoRaciocinio(raciocinio, segundos));
    fala.firstChild.open = abertoAntes;
  }
  const corpo = el('div', 'corpo');
  corpo.append(markdown(m.content));
  const acoes = el('div', 'acoes');
  acoes.append(botaoCopiar(() => m.content, 'Copiar resposta', () => corpo));
  if (i === aberta.mensagens.length - 1) {
    acoes.append(botaoIcone('refazer', 'Gerar outra resposta', () => { rodada = refazer(); }, 'so-parado'));
    const { versoes } = aberta;
    const n = versoes?.indexOf(m) ?? -1;
    if (n >= 0 && versoes.length > 1) {
      const ir = (passo) => trocarVersao(versoes[n + passo]);
      const antes = botaoIcone('anterior', 'Resposta anterior', () => ir(-1), 'so-parado');
      const depois = botaoIcone('proxima', 'Próxima resposta', () => ir(1), 'so-parado');
      antes.disabled = n === 0;
      depois.disabled = n === versoes.length - 1;
      acoes.append(antes, el('span', '', `${n + 1} de ${versoes.length}`), depois);
    }
  }
  if (tempos) acoes.append(el('span', 'medida', `${numero(tempos.predicted_n, 0)} tokens, ${numero(tempos.predicted_per_second)} por segundo`));
  else if (cortada) acoes.append(el('span', 'medida', 'Resposta interrompida'));
  fala.append(corpo, acoes);
  return fala;
}

/** Sem `segundos`, o modelo ainda está raciocinando. */
function blocoRaciocinio(texto, segundos) {
  const d = el('details', 'pensando');
  const s = el('summary');
  s.append(icone('ideia'), el('span', '', segundos === undefined ? 'Raciocinando' : `Raciocinou por ${numero(Math.max(segundos, 1), 0)} s`), icone('seta'));
  d.append(s, el('div', '', texto));
  return d;
}

const avisarEspera = () => avisar('O modelo não está pronto. Espere ele carregar ou escolha outro no topo.', null, true);

function editar(fala, m, i, rascunho = m.content) {
  if (emCurso) return;
  const caixa = el('form', 'edicao');
  caixa.action = '/search'; // ver o comentário em index.html
  const campo = el('textarea');
  const acoes = el('div');
  const enviarEdicao = el('button', 'forte', 'Enviar');
  campo.value = rascunho;
  campo.setAttribute('aria-label', 'Editar mensagem');
  campo.spellcheck = false;
  campo.setAttribute('writingsuggestions', 'false');
  acoes.append(botao('', 'Cancelar', desenharConversa), enviarEdicao);
  caixa.append(campo, acoes);
  caixa.onsubmit = (e) => {
    e.preventDefault();
    const texto = campo.value.trim();
    if (!texto) return;
    if (estado.fase !== 'pronto') return avisarEspera();
    // Título automático acompanha a pergunta; o que o usuário escolheu, não.
    if (i === 0 && aberta.titulo === tituloDe(m.content)) aberta.titulo = '';
    const c = aberta;
    rodada = rodar(c, [...c.mensagens.slice(0, i), { role: 'user', content: texto }]).then((feito) => {
      if (feito || c !== aberta) return;
      // Sem resposta, reabre a edição com o que foi escrito.
      editar($('conversa').children[i], m, i, texto);
    });
  };
  campo.onkeydown = (e) => {
    if (e.key === 'Escape') { e.stopPropagation(); desenharConversa(); }
    else enterEnvia(e, caixa);
  };
  campo.oninput = () => ajustarAltura(campo);
  fala.classList.add('editando');
  fala.replaceChildren(caixa);
  ajustarAltura(campo);
  campo.focus();
}

async function refazer() {
  const c = aberta;
  const atual = c.mensagens.at(-1);
  if (emCurso || atual?.role !== 'assistant') return;
  if (estado.fase !== 'pronto') return avisarEspera();
  const versoes = c.versoes?.includes(atual) ? c.versoes : [atual];
  await rodar(c, c.mensagens.slice(0, -1), versoes);
}

function trocarVersao(m) {
  aberta.mensagens = [...aberta.mensagens.slice(0, -1), m];
  desenharConversa();
  salvar(aberta);
}

/** Pede uma resposta para `mensagens`. Se não sair nada, a conversa volta a ser
 *  o que era. Devolve se houve resposta. */
async function rodar(c, mensagens, versoes) {
  navegacao++;
  const antes = c.mensagens;
  const controle = new AbortController();
  emCurso = controle;
  c.modelo = estado.nome;
  c.mensagens = mensagens;
  avisar(null);
  atualizarEnvio();
  desenharConversa();
  const { nova, falha } = await gerar(c, controle);
  if (emCurso === controle) emCurso = null;
  atualizarEnvio();

  c.mensagens = nova ? [...mensagens, nova] : antes;
  if (nova) c.versoes = versoes ? [...versoes, nova] : null;
  if (c === aberta) {
    desenharConversa();
    if (grudado) irParaOFim();
    if (falha) avisar(nova ? 'A resposta parou antes do fim.' : 'Não consegui responder. O motor informou:', falha);
    else if (nova) anunciar('Resposta pronta');
  }
  if (nova) await salvar(c);
  return !!nova;
}

/** Escreve a resposta na tela conforme ela chega. */
async function gerar(c, controle) {
  const fala = el('div', 'fala ia');
  const espera = el('div', 'espera', 'Lendo sua mensagem');
  const corpo = el('div', 'corpo');
  fala.append(corpo, espera);
  $('conversa').append(fala);
  irParaOFim();

  let texto = '';
  let raciocinio = '';
  let inicio = 0;
  let segundos;
  let tempos = null;
  let pensando = null;
  let agendado = false;
  const desenhar = () => {
    agendado = false;
    if (c !== aberta || emCurso !== controle) return;
    if (raciocinio && !pensando) {
      pensando = blocoRaciocinio('');
      fala.prepend(pensando);
    }
    if (pensando) {
      pensando.lastChild.textContent = raciocinio;
      if (segundos !== undefined) pensando.querySelector('span').textContent = `Raciocinou por ${numero(Math.max(segundos, 1), 0)} s`;
    }
    espera.hidden = !!texto;
    espera.textContent = raciocinio ? 'Pensando na resposta' : 'Lendo sua mensagem';
    trocarFim(corpo, markdown(texto));
    if (grudado) irParaOFim();
  };

  let falha = null;
  try {
    const pensar = $('raciocinio').getAttribute('aria-pressed') === 'true';
    const r = await api('conversa', {
      messages: c.mensagens,
      stream: true,
      sse_ping_interval: 1, // é no ping que o motor percebe um "Parar" durante a leitura
      chat_template_kwargs: { enable_thinking: pensar },
      ...(pensar ? {} : { reasoning_effort: 'none' }),
    }, { signal: controle.signal });
    if (!r.ok) {
      const t = await r.text();
      let msg = t;
      try { const j = JSON.parse(t); msg = j.erro || (j.error && doMotor(j.error)) || t; } catch { /* texto puro */ }
      throw new Error(msg);
    }
    const leitor = r.body.pipeThrough(new TextDecoderStream()).getReader();
    let resto = '';
    for (;;) {
      const { done, value } = await leitor.read();
      if (done) break;
      const linhas = (resto + value).split('\n');
      resto = linhas.pop();
      for (const l of linhas) {
        if (!l.startsWith('data: ') || l === 'data: [DONE]') continue;
        const j = JSON.parse(l.slice(6));
        if (j.error) throw new Error(doMotor(j.error));
        if (j.choices?.[0]?.finish_reason === 'length') {
          falha = 'A conversa chegou ao limite do contexto. Comece outra ou aumente o contexto em "Modelos e computador".';
        }
        const d = j.choices?.[0]?.delta || {};
        if (d.reasoning_content) {
          inicio ||= performance.now();
          raciocinio += d.reasoning_content;
        }
        if (d.content) {
          if (inicio) segundos ??= (performance.now() - inicio) / 1000;
          texto += d.content;
        }
        if (j.timings) tempos = j.timings;
      }
      if (!agendado) { agendado = true; requestAnimationFrame(desenhar); }
    }
  } catch (e) {
    if (e.name !== 'AbortError') falha = e.message;
  }
  if (!texto.trim()) return { falha: falha ?? (controle.signal.aborted ? null : 'o modelo terminou sem escrever uma resposta') };
  const nova = { role: 'assistant', content: texto };
  detalhes.set(nova, { raciocinio, segundos: segundos ?? 0, tempos, cortada: !tempos, abertoAntes: !!pensando?.open });
  return { nova, falha };
}

/** Mantém os blocos que não mudaram: a seleção e os botões deles continuam
 *  valendo, e o navegador não refaz a resposta inteira a cada palavra. */
function trocarFim(corpo, desenho) {
  const novos = [...desenho.childNodes];
  let iguais = 0;
  while (iguais < novos.length && corpo.childNodes[iguais]?.isEqualNode(novos[iguais])) iguais++;
  while (corpo.childNodes.length > iguais) corpo.lastChild.remove();
  corpo.append(...novos.slice(iguais));
}

/* ---------- Rolagem ---------- */

let grudado = true; // acompanha o texto até o usuário rolar para cima

function irParaOFim() {
  const r = $('rolagem');
  r.scrollTop = r.scrollHeight;
  grudado = true;
  $('descer').hidden = true;
}

let ultimaPosicao = 0;
$('rolagem').onscroll = () => {
  const r = $('rolagem');
  const falta = r.scrollHeight - r.scrollTop - r.clientHeight;
  if (r.scrollTop < ultimaPosicao && falta > 8) grudado = false;
  else if (falta <= 8) grudado = true;
  ultimaPosicao = r.scrollTop;
  $('descer').hidden = falta < 120;
};
$('descer').onclick = irParaOFim;

/* ---------- Conversas salvas ---------- */

function tituloDe(pergunta) {
  const t = [...pergunta.replace(/\s+/g, ' ').trim()]; // por caractere, para não partir um emoji
  return t.length > 60 ? t.slice(0, 60).join('').trimEnd() + '…' : t.join('');
}

function salvar(c) {
  const mensagens = c.mensagens;
  // Em fila: duas gravações da mesma conversa nunca criam dois arquivos.
  c.fila = (c.fila || Promise.resolve()).then(async () => {
    if (c.apagada) return;
    c.titulo ||= tituloDe(mensagens[0].content);
    const r = await api('conversas/salvar', { id: c.id, titulo: c.titulo, modelo: c.modelo, mensagens, alterada: c.alterada });
    const j = await r.json();
    if (!r.ok) throw new Error(j.erro);
    if (c.id && c.id !== j.id) {
      emMemoria.delete(c.id);
      avisar('Esta conversa foi mudada ou apagada em outra janela. Guardei a versão desta janela à parte.', null, true);
    }
    c.id = j.id;
    c.alterada = j.alterada;
    emMemoria.set(c.id, c);
    canal.postMessage(c.id);
    await listarGuardadas();
  }).then(() => { c.pendente = false; }, (e) => { c.pendente = true; avisar(`Esta conversa não foi salva: ${e.message}.`); });
  return c.fila;
}

/** Só pergunta quando o pendrive recusou a conversa que está na tela. */
async function podeSair() {
  if (aberta.pendente) await salvar(aberta);
  return !aberta.pendente || confirm('Esta conversa não foi salva no pendrive e vai se perder. Continuar mesmo assim?');
}

async function listarGuardadas() {
  const r = await api('conversas');
  if (!r.ok) return;
  guardadas = await r.json();
  desenharGuardadas();
}

function periodo(g) {
  if (g.titulo === null) return 'Danificadas';
  const inicioDoDia = (d) => new Date(d.getFullYear(), d.getMonth(), d.getDate());
  const d = new Date(g.alterada);
  const dias = Math.round((inicioDoDia(new Date()) - inicioDoDia(d)) / 864e5);
  if (dias <= 0) return 'Hoje';
  if (dias === 1) return 'Ontem';
  if (dias <= 7) return 'Últimos 7 dias';
  if (dias <= 30) return 'Últimos 30 dias';
  const mes = d.toLocaleDateString('pt-BR', { month: 'long', year: 'numeric' });
  return mes[0].toUpperCase() + mes.slice(1);
}

const semAcento = (t) => t.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

function desenharGuardadas() {
  const nav = $('guardadas');
  if (nav.querySelector('input')) return; // não interrompe quem está renomeando
  const busca = semAcento($('busca').value.trim());
  const vistas = guardadas.filter((g) => semAcento(g.titulo ?? '').includes(busca));
  if (!vistas.length) {
    nav.replaceChildren(el('p', 'fraco', busca ? 'Nenhuma conversa com esse título.' : 'Suas conversas aparecem aqui.'));
    return;
  }
  const grupos = new Map();
  for (const g of vistas) {
    const p = periodo(g);
    if (!grupos.has(p)) grupos.set(p, []);
    grupos.get(p).push(g);
  }
  const topo = nav.scrollTop;
  const focado = nav.contains(document.activeElement) && document.activeElement.closest('li')?.dataset.id;
  nav.replaceChildren(...[...grupos].flatMap(([nome, itens]) => {
    const ul = el('ul');
    ul.append(...itens.map(itemGuardado));
    return [el('h2', '', nome), ul];
  }));
  nav.scrollTop = topo;
  if (focado) (nav.querySelector(`[data-id="${focado}"] .abrir`) ?? $('texto')).focus();
}

function itemGuardado(g) {
  const titulo = g.titulo ?? 'Conversa danificada';
  const li = el('li', g.id === aberta.id ? 'atual' : '');
  const abrir = botao('abrir', titulo, () => abrirGuardada(g.id));
  abrir.title = titulo;
  li.dataset.id = g.id;
  if (g.id === aberta.id) abrir.setAttribute('aria-current', 'true');
  const mais = botaoIcone('mais', `Opções de ${titulo}`, () => prepararMenu(g, li));
  mais.popoverTargetElement = $('menu-conversa');
  li.append(abrir, mais);
  return li;
}

/** Muda a cada ida a outra conversa e a cada pergunta. */
let navegacao = 0;

async function abrirGuardada(id) {
  if (id !== aberta.id) {
    if (!await podeSair()) return;
    const vez = ++navegacao;
    let c = emMemoria.get(id);
    if (!c) {
      const r = await api('conversas/ler', { id });
      const j = await r.json();
      if (vez !== navegacao) return; // enquanto lia, foi para outro lugar
      if (!r.ok) return avisar(`Não consegui abrir: ${j.erro}.`);
      c = { id, ...j };
      emMemoria.set(id, c);
    }
    avisar(null);
    mostrar(c);
  }
  if (estreita.matches) mostrarLateral(false);
}

/** Conversa e linha a que o menu aberto se refere. */
let alvo = null;

function prepararMenu(g, li) {
  // Com o menu de outra conversa aberto, o clique só o fecharia.
  if (alvo && alvo.g.id !== g.id && $('menu-conversa').matches(':popover-open')) {
    alvo.li.classList.remove('com-menu');
    $('menu-conversa').hidePopover();
  }
  alvo = { g, li };
  $('renomear').hidden = g.titulo === null;
  $('apagar').classList.remove('certeza');
  $('apagar').querySelector('span').textContent = 'Apagar';
}

$('renomear').onclick = () => {
  const { g } = alvo;
  $('menu-conversa').hidePopover();
  // A lista pode ter sido refeita com o menu aberto.
  const li = [...$('guardadas').querySelectorAll('li')].find((l) => l.dataset.id === g.id);
  if (!li) return;
  const campo = el('input');
  campo.value = g.titulo;
  campo.setAttribute('form', 'solto');
  campo.maxLength = 120;
  campo.spellcheck = false;
  campo.setAttribute('writingsuggestions', 'false');
  campo.setAttribute('aria-label', 'Novo título');
  let feito = false;
  const terminar = async (guardar) => {
    if (feito) return;
    feito = true;
    const titulo = campo.value.trim();
    campo.remove();
    if (guardar && titulo && titulo !== g.titulo) await renomear(g.id, titulo);
    desenharGuardadas();
  };
  campo.onkeydown = (e) => {
    if (e.key === 'Enter') terminar(true);
    if (e.key === 'Escape') { e.stopPropagation(); terminar(false); }
  };
  campo.onblur = () => terminar(true);
  li.replaceChildren(campo);
  campo.select();
};

async function renomear(id, titulo) {
  const c = emMemoria.get(id) ?? {};
  // Na mesma fila de salvar, para uma gravação não desfazer a outra.
  const pedido = (c.fila || Promise.resolve()).then(async () => {
    const r = await api('conversas/renomear', { id, titulo });
    if (r.ok) c.titulo = titulo;
    return r;
  });
  c.fila = pedido.catch(() => {});
  const r = await pedido;
  if (!r.ok) return avisar(`Não consegui renomear: ${(await r.json()).erro}.`);
  canal.postMessage(id);
  await listarGuardadas();
}

// Apagar não tem volta: pede um segundo clique.
$('apagar').onclick = () => {
  const b = $('apagar');
  if (!b.classList.contains('certeza')) {
    b.classList.add('certeza');
    b.querySelector('span').textContent = 'Apagar de vez?';
    return;
  }
  $('menu-conversa').hidePopover();
  apagar(alvo.g.id);
};

async function apagar(id) {
  const c = emMemoria.get(id);
  if (c) {
    c.apagada = true; // uma resposta ainda em curso não pode recriar o arquivo
    await c.fila;
  }
  const r = await api('conversas/apagar', { id });
  if (!r.ok && r.status !== 404) {
    if (c) c.apagada = false;
    return avisar(`Não consegui apagar: ${(await r.json()).erro}.`);
  }
  emMemoria.delete(id);
  canal.postMessage(id);
  if (aberta.id === id) mostrar(novaConversa());
  await listarGuardadas();
}

/* ---------- Menus e barra lateral ---------- */

function posicionar(menu, origem) {
  const r = origem.getBoundingClientRect();
  const { offsetWidth: w, offsetHeight: h } = menu;
  menu.style.left = Math.max(8, Math.min(r.left, innerWidth - w - 8)) + 'px';
  menu.style.top = (r.bottom + h + 12 > innerHeight && r.top > h + 12 ? r.top - h - 4 : r.bottom + 4) + 'px';
}

$('menu-modelos').ontoggle = (e) => {
  if (e.newState !== 'open') return;
  const por = () => posicionar($('menu-modelos'), $('modelo'));
  por();
  carregarInventario().then(por, () => {}); // um modelo pode ter sido copiado agora
};
$('menu-conversa').ontoggle = (e) => {
  const abriu = e.newState === 'open';
  alvo?.li.classList.toggle('com-menu', abriu);
  if (abriu) posicionar($('menu-conversa'), alvo.li.querySelector('.icone'));
};

function mostrarLateral(sim) {
  document.body.classList.toggle('sem-lateral', !sim);
}
estreita.onchange = () => mostrarLateral(!estreita.matches);
mostrarLateral(!estreita.matches);

$('fechar-lateral').onclick = $('sombra').onclick = () => mostrarLateral(false);
$('abrir-lateral').onclick = () => mostrarLateral(true);
$('busca').oninput = desenharGuardadas;

/* ---------- Campo de mensagem ---------- */

function ajustarAltura(t) {
  t.style.height = 'auto';
  t.style.height = t.scrollHeight + 'px';
}

function enterEnvia(e, form) {
  if (e.key !== 'Enter' || e.shiftKey || e.isComposing) return;
  e.preventDefault();
  if (!emCurso) form.requestSubmit();
}

function atualizarEnvio() {
  const b = $('enviar');
  document.body.classList.toggle('respondendo', !!emCurso);
  trocarIcone(b, emCurso ? 'parar' : 'enviar');
  b.setAttribute('aria-label', emCurso ? 'Parar' : 'Enviar');
  b.title = emCurso ? 'Parar (Esc)' : 'Enviar (Enter)';
  b.disabled = !emCurso && (estado.fase !== 'pronto' || !$('texto').value.trim());
}

function escrever(texto) {
  $('texto').value = texto;
  ajustarAltura($('texto'));
  atualizarEnvio();
}

async function enviar(texto) {
  const c = aberta;
  escrever('');
  // Uma pergunta que ficou sem resposta vai junto: o modelo espera as falas alternadas.
  const solta = c.mensagens.at(-1)?.role === 'user' ? c.mensagens.at(-1).content : null;
  const base = solta === null ? c.mensagens : c.mensagens.slice(0, -1);
  const mensagens = [...base, { role: 'user', content: solta === null ? texto : solta + '\n\n' + texto }];
  const feito = await rodar(c, mensagens);
  // Sem resposta, a pergunta volta para a caixa em vez de se perder.
  if (feito) return;
  if (c === aberta) return escrever([texto, $('texto').value].filter(Boolean).join('\n\n'));
  c.mensagens = mensagens;
  await salvar(c);
}

$('form').onsubmit = (e) => {
  e.preventDefault();
  $('texto').focus(); // o botão some do teclado quando a resposta acaba
  if (emCurso) return emCurso.abort();
  const texto = $('texto').value.trim();
  if (texto && estado.fase === 'pronto') rodada = enviar(texto);
};
$('form').onclick = (e) => { if (!e.target.closest('button')) $('texto').focus(); };
$('texto').oninput = () => { ajustarAltura($('texto')); atualizarEnvio(); };
$('texto').onkeydown = (e) => enterEnvia(e, $('form'));
$('raciocinio').onclick = () => {
  const b = $('raciocinio');
  b.setAttribute('aria-pressed', b.getAttribute('aria-pressed') !== 'true');
};
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && e.target !== $('busca') && !document.querySelector(':popover-open, dialog[open]')) emCurso?.abort();
});

$('ideias').append(...[
  ['Resumir um texto', 'Resuma em poucos tópicos o texto abaixo:\n\n'],
  ['Escrever um e-mail', 'Escreva um e-mail curto e educado para '],
  ['Explicar um assunto', 'Explique de um jeito simples '],
  ['Ajudar com código', 'Me ajude com este código:\n\n'],
].map(([nome, texto]) => botao('', nome, () => {
  escrever(texto + $('texto').value);
  $('texto').focus();
  $('texto').setSelectionRange(texto.length, texto.length);
})));

/* ---------- Demais botões ---------- */

$('nova').onclick = $('nova-topo').onclick = async () => {
  if (!await podeSair()) return;
  avisar(null);
  mostrar(novaConversa());
  if (estreita.matches) mostrarLateral(false);
  $('texto').focus();
};
$('solto').onsubmit = (e) => e.preventDefault();
$('gerenciar').onclick = abrirModelos;
$('ajustar').onclick = () => { $('menu-modelos').hidePopover(); abrirModelos(); };
$('fechar').onclick = () => $('modelos').close();
$('atualizar').onclick = carregarInventario;
$('pasta').onclick = () => api('abrir-pasta', {});
$('form-externo').onsubmit = async (e) => {
  e.preventDefault();
  const caminho = $('externo').value.trim().replace(/^"|"$/g, '');
  if (caminho && await escolher(caminho)) $('externo').value = '';
};
$('encerrar').onclick = async () => {
  emCurso?.abort();
  await rodada; // guarda o que já tinha sido respondido
  if (!await podeSair()) return;
  encerrada = true;
  await api('encerrar', {}).catch(() => {});
  const fim = el('div', '');
  fim.id = 'fim';
  fim.append(el('h1', '', 'Pandora encerrada'), el('p', 'fraco', 'Já pode remover o pendrive com segurança e fechar esta janela.'));
  document.body.replaceChildren(fim);
};
// O que ainda está sendo escrito só é salvo no fim: pergunta antes de fechar.
window.onbeforeunload = (e) => { if (emCurso || aberta.pendente) e.preventDefault(); };
// Voltou da pasta de modelos: mostra o que foi copiado.
window.onfocus = () => { if ($('modelos').open) carregarInventario(); };

carregarInventario().catch(() => {});
listarGuardadas().catch(() => {});
acompanhar();
$('texto').focus();
