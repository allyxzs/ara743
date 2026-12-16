#!/usr/bin/env python3
"""Gera assets/logo.svg, assets/print.png e assets/demo.gif do ARA 743.

Print e GIF são desenhados com PIL: o balcão do cartório — livro de
tombo de capa dura aberto sobre madeira, margem vermelha, carimbos e
selo dourado. Determinístico, sem rede.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")
os.makedirs(ASSETS, exist_ok=True)

SERIF_B = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"
SANS_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"


def fonte(caminho, tamanho):
    return ImageFont.truetype(caminho, tamanho)


LOGO = """<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240" viewBox="0 0 240 240">
  <rect x="34" y="26" width="172" height="188" rx="10" fill="#7a2e22"/>
  <rect x="46" y="38" width="148" height="164" rx="4" fill="#f7efdb"/>
  <line x1="78" y1="38" x2="78" y2="202" stroke="#a52a21" stroke-width="3"/>
  <g stroke="#c9b48a" stroke-width="2">
    <line x1="46" y1="78" x2="194" y2="78"/><line x1="46" y1="108" x2="194" y2="108"/>
    <line x1="46" y1="138" x2="194" y2="138"/><line x1="46" y1="168" x2="194" y2="168"/>
  </g>
  <text x="136" y="70" text-anchor="middle" font-family="Georgia,serif" font-size="30" font-weight="bold" fill="#3b2a1a">743</text>
  <g transform="rotate(-10 136 140)">
    <rect x="66" y="118" width="140" height="44" fill="none" stroke="#a52a21" stroke-width="4"/>
    <text x="136" y="148" text-anchor="middle" font-family="Georgia,serif" font-size="21" font-weight="bold" fill="#a52a21">REGISTRADO</text>
  </g>
  <circle cx="188" cy="196" r="26" fill="#c9971c" stroke="#8a6508" stroke-width="3"/>
  <text x="188" y="204" text-anchor="middle" font-family="Georgia,serif" font-size="17" font-weight="bold" fill="#4d3803">ARA</text>
</svg>
"""

LINHAS = [
    ("http-cliente — MIT", "permissiva", (46, 107, 52)),
    ("tls-nativo — Apache-2.0", "permissiva", (46, 107, 52)),
    ("banco-embarcado — MPL", "copyleft fraco", (154, 106, 0)),
    ("relatorios-pdf — GPL-3.0", "copyleft forte", (165, 42, 33)),
    ("servidor-rede — AGPL", "copyleft forte", (165, 42, 33)),
    ("plugin-misterioso — ?", "desconhecida", (90, 70, 50)),
]


def desenhar(progresso=1.0, carimbo=1.0):
    """progresso: fração das linhas lavradas; carimbo: 0..1 descida do carimbo."""
    img = Image.new("RGB", (1200, 750), (93, 65, 38))
    d = ImageDraw.Draw(img, "RGBA")
    for x in range(0, 1200, 150):  # tábuas do balcão
        d.rectangle([x, 0, x + 74, 750], fill=(84, 58, 33))
        d.line([x, 0, x, 750], fill=(60, 40, 20), width=3)
    d.text((600, 44), "CARTÓRIO DE REGISTRO", font=fonte(SERIF_B, 40),
           fill=(243, 229, 195), anchor="mm")
    d.text((600, 84), "ARA 743 · Análise de Licenças — livro de tombo das dependências",
           font=fonte(SERIF, 21), fill=(226, 207, 163), anchor="mm")
    # capa dura + páginas
    d.rounded_rectangle([110, 118, 1090, 690], 14, fill=(122, 46, 34))
    d.rounded_rectangle([126, 132, 1074, 676], 6, fill=(94, 33, 23))
    for (x0, x1) in [(140, 592), (608, 1060)]:
        d.rectangle([x0, 146, x1, 662], fill=(247, 239, 219))
        for y in range(210, 662, 34):
            d.line([x0, y, x1, y], fill=(201, 180, 138), width=1)
        d.line([x0 + 52, 146, x0 + 52, 662], fill=(165, 42, 33), width=2)
    d.rectangle([592, 146, 608, 662], fill=(225, 210, 175))
    d.text((366, 178), "TERMO DE APRESENTAÇÃO", font=fonte(SERIF_B, 23),
           fill=(59, 42, 26), anchor="mm")
    d.text((834, 178), "LIVRO DE TOMBO", font=fonte(SERIF_B, 23),
           fill=(59, 42, 26), anchor="mm")
    termo = ["projeto: vitrine-exemplo", "licença: MIT · distribuição: binário",
             "", "10 dependências apresentadas", "para lavratura e conferência", "",
             "5 permissivas · 1 copyleft fraco", "3 copyleft forte · 1 desconhecida"]
    for i, t in enumerate(termo):
        d.text((212, 232 + i * 36), t, font=fonte(SERIF, 20), fill=(59, 42, 26))
    # selo dourado
    d.ellipse([468, 540, 560, 632], fill=(201, 151, 28), outline=(138, 101, 8), width=4)
    d.text((514, 578), "ARA", font=fonte(SERIF_B, 24), fill=(77, 56, 3), anchor="mm")
    d.text((514, 606), "743", font=fonte(SERIF_B, 24), fill=(77, 56, 3), anchor="mm")
    # linhas lavradas
    visiveis = int(round(progresso * len(LINHAS)))
    for i, (texto, familia, cor) in enumerate(LINHAS[:visiveis]):
        y = 232 + i * 52
        d.text((680, y), texto, font=fonte(SERIF, 17), fill=(59, 42, 26))
        d.text((1042, y), familia, font=fonte(SANS_B, 16), fill=cor, anchor="ra")
    if carimbo > 0:
        # carimbo descendo sobre a página direita
        escala = 1.6 - 0.6 * carimbo
        cx, cy = 834, 574
        w, h = int(360 * escala), int(92 * escala)
        camada = Image.new("RGBA", (1200, 750), (0, 0, 0, 0))
        dc = ImageDraw.Draw(camada)
        dc.rectangle([cx - w // 2, cy - h // 2, cx + w // 2, cy + h // 2],
                     outline=(165, 42, 33, 235), width=max(3, int(6 * escala)))
        dc.text((cx, cy), "NÃO REGISTRAR", font=fonte(SERIF_B, int(40 * escala)),
                fill=(165, 42, 33, 235), anchor="mm")
        camada = camada.rotate(6, resample=Image.BICUBIC, center=(cx, cy))
        img.paste(Image.alpha_composite(img.convert("RGBA"), camada).convert("RGB"), (0, 0))
        d = ImageDraw.Draw(img)
        d.text((834, 640), "nota 42/100 — 3 conflitos", font=fonte(SERIF_B, 20),
               fill=(165, 42, 33), anchor="mm")
    d.text((600, 722), "127.0.0.1:7430 · local e privado · heurística de triagem, não parecer jurídico",
           font=fonte(SERIF, 17), fill=(226, 207, 163), anchor="mm")
    return img


def main():
    with open(os.path.join(ASSETS, "logo.svg"), "w", encoding="utf-8") as f:
        f.write(LOGO)
    desenhar(1.0, 1.0).save(os.path.join(ASSETS, "print.png"))
    quadros = []
    for i in range(14):
        if i < 8:
            quadros.append(desenhar(i / 7, 0.0))
        else:
            quadros.append(desenhar(1.0, min(1.0, (i - 7) / 3)))
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print("assets do ARA 743 gerados: logo.svg, print.png, demo.gif")


if __name__ == "__main__":
    main()
