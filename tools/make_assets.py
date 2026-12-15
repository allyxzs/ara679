#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (880x500) com PIL.

Cena: livro de auditoria contábil aberto sobre mesa de madeira escura —
páginas pautadas creme, lançamentos em tinta (dados reais da demo),
óculos redondos e caneta tinteiro sobre a página, selo de cera ÍNTEGRO.
No GIF as linhas são lançadas uma a uma e o selo carimba no fim.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 880, 500
TINTA = (36, 48, 77)
CREME = (247, 239, 219)
PAUTA = (185, 196, 214)
VERMELHO = (158, 43, 37)


def fonte(tamanho, negrito=False, mono=False):
    if mono:
        nomes = ["DejaVuSansMono-Bold.ttf" if negrito else "DejaVuSansMono.ttf"]
    else:
        nomes = ["DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf",
                 "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"]
    for nome in nomes:
        caminho = "/usr/share/fonts/truetype/dejavu/" + nome
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


# Lançamentos reais da demo (hora, quem, o quê, regra, selo curto).
LINHAS = [
    ("08:00", "robo-backup", "copiar pasta documentos", "backup-diario", "#259d36afdf"),
    ("08:05", "robo-backup", "verificar copia 2026-12-15", "backup-diario", "#115e5a2310"),
    ("09:12", "organizador", "mover fatura-dezembro.pdf", "organizar-downloads", "#94c88f514c"),
    ("09:13", "organizador", "renomear IMG_2041.jpg", "organizar-fotos", "#565520bcc6"),
    ("10:30", "vigia", "bloquear login token=••••", "protecao-login", "#0c83920a0c"),
    ("11:00", "robo-backup", "apagar copia antiga", "retencao-30-dias", "#c787efed6d"),
    ("11:20", "publicador", "publicar relatorio semanal", "publicar-sexta", "#9c9089eb24"),
    ("12:00", "organizador", "mover contrato.pdf", "organizar-downloads", "#a53512ee5e"),
]


def cena(n_linhas, selo_escala=0.0):
    img = Image.new("RGB", (L, A), (61, 40, 23))
    dr = ImageDraw.Draw(img)
    # Tábuas da mesa de madeira escura.
    for x in range(0, L, 122):
        dr.line([(x, 0), (x, A)], fill=(46, 30, 16), width=4)
        dr.line([(x + 3, 0), (x + 3, A)], fill=(74, 50, 30), width=2)
    # Capa e páginas do livro aberto.
    dr.rounded_rectangle([36, 64, 844, 472], 10, fill=(93, 59, 24))
    dr.rectangle([50, 76, 436, 460], fill=CREME)
    dr.rectangle([444, 76, 830, 460], fill=CREME)
    dr.rectangle([436, 76, 444, 460], fill=(216, 201, 163))
    for pagina_x in (50, 444):
        for y in range(108, 456, 32):
            dr.line([(pagina_x + 8, y), (pagina_x + 378, y)], fill=PAUTA, width=1)
        dr.line([(pagina_x + 30, 76), (pagina_x + 30, 460)], fill=(196, 106, 94), width=2)

    # Página esquerda: título e resumo do período.
    dr.text((92, 88), "Livro de Auditoria", font=fonte(25, True), fill=TINTA)
    dr.text((92, 122), "ARA 679 · Auditor de Automações", font=fonte(14), fill=(106, 90, 68))
    dr.line([(92, 146), (420, 146)], fill=TINTA, width=2)
    resumo = [
        "8 lançamentos · 08:00 a 12:00",
        "por ator: organizador (3),",
        "  robo-backup (3), vigia (1),",
        "  publicador (1)",
        "por regra: backup-diario (2),",
        "  organizar-downloads (2)…",
        "adulteração de teste: detectada",
        "  no registro 5",
    ]
    for i, texto in enumerate(resumo):
        dr.text((92, 158 + i * 32), texto, font=fonte(15), fill=TINTA)

    # Página direita: lançamentos em tinta, um por pauta.
    dr.text((486, 88), "lançamentos do dia",
            font=fonte(13, True), fill=(90, 70, 50))
    for i, (hora, quem, oque, regra, selo) in enumerate(LINHAS[:n_linhas]):
        y = 118 + i * 40
        cor = VERMELHO if quem == "vigia" else TINTA
        dr.text((486, y), f"{hora}  {quem}", font=fonte(14, True), fill=cor)
        dr.text((486, y + 18), f"{oque} [{regra}]", font=fonte(12), fill=TINTA)
        dr.text((816, y + 2), selo, font=fonte(11, mono=True), fill=(90, 70, 50),
                anchor="ra")

    # Óculos redondos sobre o canto da página direita.
    for cx in (724, 792):
        dr.ellipse([cx - 27, 58, cx + 27, 112], outline=(46, 33, 16), width=5)
        dr.line([(cx - 14, 100), (cx + 13, 70)], fill=(255, 255, 255), width=3)
    dr.arc([747, 66, 769, 92], 180, 360, fill=(46, 33, 16), width=5)

    # Caneta tinteiro repousando embaixo dos lançamentos.
    dr.polygon([(520, 438), (760, 420), (764, 436), (534, 452)], fill=(29, 42, 71))
    dr.polygon([(520, 438), (486, 448), (534, 452)], fill=(201, 164, 92))
    dr.line([(520, 438), (760, 420)], fill=(49, 67, 106), width=4)
    dr.rectangle([748, 416, 768, 440], fill=(201, 164, 92))

    # Selo de cera carimbando no fim da animação (página do resumo).
    if selo_escala > 0:
        r = int(48 * selo_escala)
        cx, cy = 356, 402
        dr.ellipse([cx - r, cy - r, cx + r, cy + r], fill=VERMELHO,
                   outline=(124, 29, 24), width=3)
        dr.ellipse([cx - r + 9, cy - r + 9, cx + r - 9, cy + r - 9],
                   outline=(243, 217, 200), width=2)
        if selo_escala > 0.7:
            dr.text((cx, cy - 16), "ÍNTEGRO", font=fonte(15, True),
                    fill=(248, 232, 216), anchor="ma")
            dr.text((cx, cy + 6), "8 selos", font=fonte(11),
                    fill=(248, 232, 216), anchor="ma")

    dr.text((36, 16), "ARA 679 — Auditor de Automações", font=fonte(26, True),
            fill=(247, 239, 219))
    dr.text((36, 46), "quem fez o quê, quando e por qual regra · hash SHA-256 encadeado",
            font=fonte(14), fill=(216, 201, 163))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(8, 1.0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i) for i in range(9)] + [cena(8, e) for e in (0.45, 0.8, 1.0, 1.0)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=260, loop=0)
    print(f"print.png e demo.gif gerados (880x500, {len(quadros)} quadros)")


if __name__ == "__main__":
    main()
