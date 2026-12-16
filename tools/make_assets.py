#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 759 com PIL.

A cena é a portaria do prédio: fachada de tijolos, marquise, guarita
com o porteiro, painel de interfone e a cancela que levanta para quem
passa (e fica baixa para quem estoura o limite).
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS = os.path.join(RAIZ, "assets")

TIJOLO = (138, 75, 50)
TIJOLO_ESCURO = (124, 66, 48)
VERDE = (39, 68, 53)
VERDE_ESCURO = (27, 47, 36)
OURO = (201, 162, 39)
CREME = (243, 234, 216)
MADEIRA = (91, 70, 50)
PELE = (217, 160, 102)
VERMELHO = (178, 58, 46)
VERDE_OK = (46, 125, 79)
AMBAR = (168, 110, 0)
METAL = (199, 203, 204)
METAL_ESCURO = (76, 81, 84)
TINTA = (46, 32, 19)


def fonte(tamanho, negrito=False):
    nome = "DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf"
    caminho = f"/usr/share/fonts/truetype/dejavu/{nome}"
    if os.path.exists(caminho):
        return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def mono(tamanho, negrito=False):
    nome = "DejaVuSansMono-Bold.ttf" if negrito else "DejaVuSansMono.ttf"
    caminho = f"/usr/share/fonts/truetype/dejavu/{nome}"
    if os.path.exists(caminho):
        return ImageFont.truetype(caminho, tamanho)
    return fonte(tamanho, negrito)


def cena(angulo_cancela=0, balao="Bom dia! Chave e ramal, por favor.",
         visor="GET /usuarios · chave-alfa", status=None, visitante_x=None):
    """angulo_cancela: 0 = fechada, 72 = aberta."""
    img = Image.new("RGB", (1200, 750), TIJOLO)
    d = ImageDraw.Draw(img)

    # tijolos
    for y in range(0, 750, 28):
        d.line([(0, y), (1200, y)], fill=TIJOLO_ESCURO, width=2)
        desloc = 45 if (y // 28) % 2 else 0
        for x in range(desloc, 1200, 90):
            d.line([(x, y), (x, y + 28)], fill=TIJOLO_ESCURO, width=2)

    # marquise
    d.rectangle([90, 36, 1110, 128], fill=VERDE, outline=VERDE_ESCURO, width=5)
    d.rectangle([90, 118, 1110, 132], fill=OURO)
    d.text((600, 52), "P O R T A R I A", font=fonte(42, True), fill=CREME, anchor="ma")
    d.text((600, 96), "ARA 759 · Gateway de APIs — toda requisição passa pelo porteiro",
           font=fonte(19), fill=(217, 201, 163), anchor="ma")

    # térreo
    d.rectangle([90, 132, 1110, 660], fill=(232, 220, 192), outline=VERDE_ESCURO, width=5)

    # guarita
    d.rectangle([130, 170, 640, 520], fill=(216, 230, 228), outline=MADEIRA, width=8)
    for x in (300, 470):
        d.line([(x, 170), (x, 520)], fill=MADEIRA, width=8)
    # balão de fala
    d.rounded_rectangle([155, 192, 615, 262], radius=18, fill=(255, 253, 244),
                        outline=MADEIRA, width=3)
    d.text((175, 206), balao, font=fonte(21, True), fill=TINTA)
    if status:
        cor = VERDE_OK if status[0] == 200 else (AMBAR if status[0] in (401, 403) else VERMELHO)
        d.text((175, 234), status[1], font=mono(17), fill=cor)
    # porteiro
    cx, cy = 385, 368
    d.ellipse([cx - 44, cy - 44, cx + 44, cy + 44], fill=PELE, outline=(138, 90, 51), width=4)
    d.pieslice([cx - 46, cy - 62, cx + 46, cy + 6], 180, 360, fill=VERDE)
    d.rectangle([cx - 46, cy - 34, cx + 46, cy - 26], fill=OURO)
    for dx in (-18, 18):
        d.ellipse([cx + dx - 5, cy - 4, cx + dx + 5, cy + 6], fill=TINTA)
    d.arc([cx - 24, cy + 8, cx + 24, cy + 40], 20, 160, fill=(74, 56, 38), width=7)
    d.rounded_rectangle([cx - 78, cy + 42, cx + 78, cy + 150], radius=30,
                        fill=VERDE, outline=VERDE_ESCURO, width=4)
    d.line([(cx, cy + 42), (cx, cy + 150)], fill=OURO, width=5)
    d.rectangle([cx + 26, cy + 66, cx + 70, cy + 86], fill=CREME, outline=OURO, width=2)
    d.text((cx + 48, cy + 69), "759", font=mono(14, True), fill=TINTA, anchor="ma")
    # balcão
    d.rectangle([130, 470, 640, 520], fill=(110, 81, 54))
    d.rectangle([130, 462, 640, 472], fill=(138, 109, 75))
    d.text((385, 484), "G U A R I T A · 127.0.0.1:7590", font=fonte(17, True),
           fill=CREME, anchor="ma")

    # interfone
    d.rounded_rectangle([690, 170, 1070, 520], radius=14, fill=METAL,
                        outline=METAL_ESCURO, width=5)
    d.text((880, 188), "INTERFONE", font=mono(26, True), fill=TINTA, anchor="ma")
    d.rectangle([720, 224, 1040, 270], fill=(29, 43, 29), outline=METAL_ESCURO, width=3)
    d.text((734, 238), visor, font=mono(13, True), fill=(159, 232, 112))
    ramais = [
        ("GET  /saude", "porta aberta · 10/60s", False),
        ("GET  /usuarios", "chave · leitura · 3/60s", True),
        ("GET  /usuarios/{id}", "chave · leitura · 3/60s", False),
        ("POST /pedidos", "chave · escrita · 2/60s", False),
    ]
    y = 284
    for nome, regra, ativo in ramais:
        fundo = (247, 232, 176) if ativo else (232, 232, 228)
        d.rounded_rectangle([720, y, 1040, y + 42], radius=8, fill=fundo,
                            outline=OURO if ativo else (107, 112, 115), width=3)
        d.text((736, y + 4), nome, font=mono(18, True), fill=TINTA)
        d.text((736, y + 24), regra, font=mono(13), fill=(85, 85, 85))
        d.ellipse([1002, y + 13, 1022, y + 33],
                  fill=VERDE_OK if ativo else (136, 136, 136), outline=(85, 85, 85), width=2)
        y += 48
    d.ellipse([858, y - 2, 902, y + 42], fill=VERMELHO, outline=(124, 36, 26), width=4)
    d.text((880, y + 8), "DIN!", font=mono(15, True), fill=(255, 255, 255), anchor="ma")

    # cancela
    d.rectangle([130, 548, 1070, 640], fill=(221, 210, 180), outline=MADEIRA, width=4)
    d.text((160, 560), "A cancela só levanta para quem passa: ramal, chave e limite.",
           font=fonte(18), fill=TINTA)
    px, py = 190, 628
    d.rectangle([px - 18, py - 44, px + 18, py], fill=(60, 60, 60))
    luz = VERDE_OK if angulo_cancela > 8 else VERMELHO
    d.ellipse([px - 9, py - 38, px + 9, py - 20], fill=luz, outline=(34, 34, 34), width=2)
    comprimento = 760
    rad = math.radians(angulo_cancela)
    fim = (px + comprimento * math.cos(rad), py - 36 - comprimento * math.sin(rad))
    # braço listrado em segmentos
    camada = Image.new("RGBA", img.size, (0, 0, 0, 0))
    dc = ImageDraw.Draw(camada)
    passos = 22
    for i in range(passos):
        t0, t1 = i / passos, (i + 1) / passos
        a = (px + (fim[0] - px) * t0, (py - 36) + (fim[1] - (py - 36)) * t0)
        b = (px + (fim[0] - px) * t1, (py - 36) + (fim[1] - (py - 36)) * t1)
        dc.line([a, b], fill=VERMELHO if i % 2 == 0 else CREME, width=15)
    mascara = Image.new("L", img.size, 0)
    ImageDraw.Draw(mascara).rectangle([132, 550, 1068, 638], fill=255)
    img.paste(camada, (0, 0), Image.composite(camada.split()[3], Image.new("L", img.size, 0), mascara))
    d = ImageDraw.Draw(img)

    # visitante (requisição) caminhando
    if visitante_x is not None:
        vx, vy = visitante_x, 612
        d.ellipse([vx - 13, vy - 52, vx + 13, vy - 26], fill=PELE, outline=(138, 90, 51), width=3)
        d.line([(vx, vy - 26), (vx, vy + 6)], fill=(60, 80, 120), width=9)
        d.line([(vx, vy + 6), (vx - 12, vy + 26)], fill=TINTA, width=6)
        d.line([(vx, vy + 6), (vx + 12, vy + 26)], fill=TINTA, width=6)
        d.rounded_rectangle([vx - 34, vy - 88, vx + 34, vy - 60], radius=8,
                            fill=(255, 253, 244), outline=MADEIRA, width=2)
        d.text((vx, vy - 82), "REQ", font=mono(15, True), fill=TINTA, anchor="ma")

    d.text((600, 690), "16 visitas no livro · 9 passaram · 2 sem chave · 1 sem escopo · 2 no limite · 404 · 405",
           font=fonte(20, True), fill=CREME, anchor="ma")
    return img


def main():
    os.makedirs(ASSETS, exist_ok=True)

    print_img = cena(
        angulo_cancela=14,
        balao="Pode subir! Anotado no livro.",
        visor="t=30s · GET /usuarios · chave-alfa",
        status=(200, "200 → encaminhada ao serviço usuarios"),
        visitante_x=560,
    )
    print_img.save(os.path.join(ASSETS, "print.png"))

    quadros = []
    # 1) visitante chega e toca a campainha
    for x in (1010, 920, 830):
        quadros.append(cena(0, "Quem é? Ramal e chave, por favor.",
                            "t=5s · GET /usuarios · chave-alfa", None, x))
    # 2) limite estourado: cancela continua baixa
    for _ in range(3):
        quadros.append(cena(0, "Calma! O limite estourou.",
                            "t=5s · GET /usuarios · chave-alfa",
                            (429, "429 → tente em 16s"), 760))
    # 3) espera a ficha recarregar… e passa
    for angulo in (0, 5, 10, 14):
        quadros.append(cena(angulo, "Agora sim: pode subir!",
                            "t=30s · GET /usuarios · chave-alfa",
                            (200, "200 → encaminhada ao serviço usuarios"), 700))
    for x in (620, 520):
        quadros.append(cena(14, "Pode subir! Anotado no livro.",
                            "t=30s · GET /usuarios · chave-alfa",
                            (200, "200 → encaminhada ao serviço usuarios"), x))

    quadros[0].save(
        os.path.join(ASSETS, "demo.gif"),
        save_all=True,
        append_images=quadros[1:],
        duration=650,
        loop=0,
    )
    print(f"print.png e demo.gif ({len(quadros)} quadros) gerados em {ASSETS}")


if __name__ == "__main__":
    main()
