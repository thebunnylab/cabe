# Cabe?

**A carga cabe no veículo? Veja antes de carregar.**

Você lista os volumes (medidas e quantidade), escolhe o veículo e o Cabe?
encaixa tudo, mostra a carga em 3D e diz a ordem de carregar. Se não cabe,
ele diz o que fica de fora — antes de o caminhão chegar.

- **Demo:** https://thebunnylab.github.io/cabe/
- **Trilha:** 07 — Logística & automação (Hack Brasil 2026)
- **Time:** The Bunny Lab — André de Moraes Barros e Ricardo Glaz

## O problema

Quem faz frete, mudança ou entrega de e-commerce escolhe o veículo no olho.
Quando erra para menos, a carga não cabe e a viagem vira duas. Quando erra
para mais, paga um caminhão maior do que precisava. Os programas de cubagem
que existem são feitos para operador logístico: pagos, pesados e em inglês.
O motorista autônomo e a pequena transportadora ficam com a trena e a
experiência.

## O que o Cabe? faz

- **Responde "cabe" ou "não cabe"** na hora, a cada mudança na lista.
- **Mostra a carga em 3D**: gire com o mouse ou o dedo, aproxime com a roda
  ou a pinça.
- **Passo a passo**: a barra embaixo carrega um volume por vez, na ordem em
  que eles entram — do fundo para a porta. O volume da vez fica branco.
- **Diz o que fica de fora** e quantos de cada tipo, para trocar de veículo
  ou dividir a carga.
- **Indica o menor veículo que leva tudo**: o maior necessário quando a
  carga não cabe, um menor (e mais barato) quando sobra espaço.
- **Respeita "só em pé"**: geladeira e máquina de lavar giram no piso, mas
  não deitam.
- **Veículos prontos e sob medida**: furgão, van, VUC, toco, carreta,
  contêineres de 20 e 40 pés, ou as medidas que você digitar.
- **Roda no aparelho**: não tem servidor, não tem cadastro, nada sai do
  navegador. Depois de aberta, a página funciona sem internet.

## Como o encaixe funciona

O baú é tratado como uma caixa (comprimento × largura × altura internos).
O método é guloso, do jeito que um carregador experiente trabalha:

1. Os volumes maiores entram primeiro.
2. Cada volume vai para o canto livre mais ao fundo em que ele cabe. As
   colunas enchem a parede do fundo antes de a carga avançar para a porta.
3. O volume pode girar para caber (os "só em pé" giram apenas no piso).
4. Nada flutua: um volume só fica sobre outros se pelo menos 70% da base
   dele estiver apoiada.
5. A ordem em que os volumes foram colocados é a ordem de carregar.

Todas as medidas são números inteiros de milímetros, então dois volumes
encostados dividem uma face exata e nenhuma conta depende de tolerância.

O código está em [`src/pack.rs`](src/pack.rs), sem dependência nenhuma, com
testes que conferem em toda carga: nenhum volume fora do baú, nenhum
sobreposto, nenhum sem apoio.

## Limites, ditos com clareza

- É uma heurística, não a solução ótima: quando ela diz "cabe", cabe do
  jeito desenhado; quando diz "não cabe", um arranjo à mão ainda pode
  resolver um caso apertado.
- O baú é uma caixa perfeita. Caixa de roda e cantos arredondados não
  entram na conta — quem precisa de folga digita a largura útil em "Sob
  medida".
- As medidas dos veículos rodoviários são valores redondos da categoria.
  As dos contêineres são as internas da ISO 668.
- Peso, distribuição por eixo e fragilidade ainda não entram na conta.
- A página foi desenhada para tela de mesa. No celular ela aparece inteira,
  reduzida.

## Como rodar

O Cabe? é escrito em Rust com o [bunny-ui](https://github.com/thebunnylab/bunny_ui),
um framework de interface que desenha a mesma tela no navegador (WebGL2),
no macOS, no Windows, no Linux, no iOS e no Android.

```bash
cargo install bunny-cli
bunny run -d web       # no navegador, em http://localhost:8080
bunny run              # como app nativo neste computador
bunny build web        # o site pronto para publicar, em build/web
cargo test             # os testes do encaixe
```

A demo publicada é a pasta `build/web` no GitHub Pages: um arquivo wasm de
1,6 MB e a cola em JavaScript do framework. Não há backend.

## Onde está cada coisa

| Arquivo | O que tem |
|---|---|
| [`src/pack.rs`](src/pack.rs) | O encaixe e os testes dele |
| [`src/vehicles.rs`](src/vehicles.rs) | Os veículos e as medidas internas |
| [`src/lib.rs`](src/lib.rs) | A página: lista, veredito, cena 3D e passo a passo |
| [`web/index.html`](web/index.html) | A página que hospeda o app no navegador |

## Sobre o código

Todo o código deste repositório foi escrito durante o Hack Brasil 2026. As
dependências são bibliotecas públicas do crates.io; a única direta é o
`bunny-ui`, o framework de código aberto do próprio time, publicado antes
do hackathon.

## Próximos passos

- Peso por volume e limite de carga do veículo.
- Várias paradas: o que desce primeiro fica perto da porta.
- Dividir a carga em dois veículos quando não cabe em um.
- Exportar a ordem de carregamento em PDF para o ajudante.
- App nativo para Android e iOS a partir do mesmo código.

## Licença

MIT — veja [`LICENSE`](LICENSE).
