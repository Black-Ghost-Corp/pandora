'use strict';

/**
 * Markdown montado só com nós de texto: nada que o modelo escreve vira HTML.
 * Links aparecem como texto, para um clique não levar a conversa para fora.
 */

const RE_LINHA = /(`+)([^]+?)\1|\*\*([^]+?)\*\*(?!\*)|(?<!\w)__(?![\s_])([^]*?[^\s_])__(?!\w)|~~([^]+?)~~|\*(?![\s*])([^*\n]*[^\s*])\*(?!\*)|(?<!\w)_(?![\s_])([^_\n]*[^\s_])_(?!\w)|\[([^\]\n]+)\]\((\S+?)\)/g;
const RE_CERCA = /^\s*(`{3,}(?!.*`)|~{3,})\s*([\w+#.-]*)/;
const RE_ITEM = /^(\s*)([-*+]|\d{1,9}[.)])(\s+|$)/;
const RE_REGUA = /^\s*([-*_])(\s*\1){2,}\s*$/;

function emLinha(destino, texto) {
  let fim = 0;
  for (const m of texto.matchAll(RE_LINHA)) {
    destino.append(texto.slice(fim, m.index));
    fim = m.index + m[0].length;
    const [, , codigo, forte, forte2, riscado, enfase, enfase2, rotulo, url] = m;
    if (codigo !== undefined) destino.append(el('code', '', codigo.trim() || codigo));
    else if (forte ?? forte2) destino.append(emLinha(el('strong'), forte ?? forte2));
    else if (riscado) destino.append(emLinha(el('s'), riscado));
    else if (enfase ?? enfase2) destino.append(emLinha(el('em'), enfase ?? enfase2));
    else destino.append(rotulo === url ? url : `${rotulo} (${url})`);
  }
  destino.append(texto.slice(fim));
  return destino;
}

function blocoCodigo(codigo, linguagem) {
  const caixa = el('div', 'codigo');
  const topo = el('div', 'codigo-topo');
  topo.append(el('span', '', linguagem || frase('código')), botaoCopiar(() => codigo, frase('Copiar código')));
  const pre = el('pre');
  pre.tabIndex = 0; // para rolar de lado com o teclado
  pre.append(el('code', '', codigo));
  caixa.append(topo, pre);
  return caixa;
}

function tabela(linhas) {
  // `\|` é uma barra dentro da célula, e <br> é o jeito usual de quebrar a linha.
  const celulas = (l) => l.trim().replace(/^\||(?<!\\)\|$/g, '').split(/(?<!\\)\|/)
    .map((c) => c.trim().replaceAll('\\|', '|').replace(/\s*<br\s*\/?>\s*/gi, '\n'));
  const t = el('table');
  linhas.forEach((l, i) => {
    if (i === 1) return; // linha de traços
    const tr = el('tr');
    for (const c of celulas(l)) tr.append(emLinha(el(i ? 'td' : 'th'), c));
    t.append(tr);
  });
  const caixa = el('div', 'tabela');
  caixa.append(t);
  return caixa;
}

/** Colunas de recuo; uma tabulação vale quatro. */
const recuo = (l) => l.match(/^\s*/)[0].replace(/\t/g, '    ').length;

/** Tira até `n` colunas de recuo, sem mexer nas tabulações que sobram. */
function desrecuar(l, n) {
  let i = 0;
  for (let c = 0; c < n && /\s/.test(l[i] ?? ''); i++) c += l[i] === '\t' ? 4 : 1;
  return l.slice(i);
}

const comecaTabela = (l, proxima) => l.includes('|') && /^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$/.test(proxima ?? '') && proxima.includes('|');

function markdown(texto) {
  return blocos(texto.split('\n'), 0);
}

function blocos(linhas, nivel) {
  const saida = document.createDocumentFragment();
  let i = 0;
  while (i < linhas.length) {
    const l = linhas[i];
    const cerca = l.match(RE_CERCA);
    if (!l.trim()) {
      i++;
    } else if (cerca) {
      const codigo = [];
      const margem = recuo(l);
      const fecha = (x) => x.trim().startsWith(cerca[1]) && !x.trim().slice(cerca[1].length).trim();
      for (i++; i < linhas.length && !fecha(linhas[i]); i++) {
        codigo.push(desrecuar(linhas[i], margem));
      }
      i++;
      saida.append(blocoCodigo(codigo.join('\n'), cerca[2]));
    } else if (RE_REGUA.test(l)) {
      saida.append(el('hr'));
      i++;
    } else if (/^\s{0,3}#{1,6}\s/.test(l)) {
      const [, marcas, titulo] = l.match(/^\s*(#+)\s+(.*?)\s*#*$/s);
      saida.append(emLinha(el(marcas.length < 3 ? 'h3' : 'h4'), titulo));
      i++;
    } else if (comecaTabela(l, linhas[i + 1])) {
      const inicio = i;
      while (i < linhas.length && linhas[i].includes('|')) i++;
      saida.append(tabela(linhas.slice(inicio, i)));
    } else if (/^\s*>/.test(l) && nivel < 8) {
      const dentro = [];
      while (i < linhas.length && /^\s*>/.test(linhas[i])) dentro.push(linhas[i++].replace(/^\s*>\s?/, ''));
      const q = el('blockquote');
      q.append(blocos(dentro, nivel + 1));
      saida.append(q);
    } else if (RE_ITEM.test(l) && nivel < 8) {
      i = lista(linhas, i, nivel, saida);
    } else {
      const paragrafo = [l.trim()];
      for (i++; i < linhas.length; i++) {
        const p = linhas[i];
        if (!p.trim() || RE_CERCA.test(p) || RE_ITEM.test(p) || RE_REGUA.test(p) || /^\s*(#{1,6}\s|>)/.test(p) || comecaTabela(p, linhas[i + 1])) break;
        paragrafo.push(p.trim());
      }
      saida.append(emLinha(el('p'), paragrafo.join('\n')));
    }
  }
  return saida;
}

/** Monta uma lista e devolve a linha onde ela termina. O que está recuado sob
 *  um item (sublista, código, parágrafo) fica dentro dele. */
function lista(linhas, i, nivel, saida) {
  const base = recuo(linhas[i]);
  const ordenada = /\d/.test(linhas[i].match(RE_ITEM)[2]);
  const l = el(ordenada ? 'ol' : 'ul');
  if (ordenada) l.start = parseInt(linhas[i], 10);
  while (i < linhas.length) {
    const m = linhas[i].match(RE_ITEM);
    if (!m || recuo(linhas[i]) > base + 1 || recuo(linhas[i]) < base || /\d/.test(m[2]) !== ordenada || RE_REGUA.test(linhas[i])) break;
    const dentro = [linhas[i].slice(m[0].length)];
    for (i++; i < linhas.length; i++) {
      let p = i; // linhas em branco só ficam no item se o que vem depois for dele
      while (p < linhas.length && !linhas[p].trim()) p++;
      if (p === linhas.length || recuo(linhas[p]) <= base + 1) break;
      dentro.push(linhas[i]);
    }
    const margem = Math.min(...dentro.slice(1).filter((x) => x.trim()).map(recuo), 99);
    const li = el('li');
    li.append(blocos([dentro[0], ...dentro.slice(1).map((x) => desrecuar(x, margem))], nivel + 1));
    // Item de uma linha só não precisa do espaço de um parágrafo.
    if (li.firstChild?.tagName === 'P') li.firstChild.replaceWith(...li.firstChild.childNodes);
    l.append(li);
    // Uma linha em branco entre itens não termina a lista.
    if (!linhas[i]?.trim() && RE_ITEM.test(linhas[i + 1] ?? '')) i++;
  }
  saida.append(l);
  return i;
}
