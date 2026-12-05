"""Sinh tep mau that (python-docx, python-pptx, reportlab) cho test rlt-docs.

Chay: python make_fixtures.py   (can: python-docx python-pptx reportlab pillow)
Tep sinh ra duoc commit (nho); khong nhung font nao, PDF dung Helvetica goc nen chi co chu khong dau.
Dung tieng Viet co dau cho DOCX/PPTX (khong can font trong tep).
"""
import io
import unicodedata

from docx import Document
from pptx import Presentation
from pptx.util import Inches
from reportlab.lib.pagesizes import A4
from reportlab.lib.pdfencrypt import StandardEncryption
from reportlab.pdfgen import canvas
from PIL import Image


def vi_docx():
    d = Document()
    d.add_heading("Báo cáo quý ba", level=1)
    # dang NFD (to hop) co y, de test chuan hoa NFC
    d.add_paragraph(unicodedata.normalize("NFD", "Nguyễn Thị Hương trình bày kết quả kinh doanh."))
    d.add_heading("Số liệu chính", level=2)
    d.add_paragraph("Doanh thu tăng", style="List Bullet")
    d.add_paragraph("Chi phí giảm", style="List Bullet")
    t = d.add_table(rows=3, cols=3)
    t.cell(0, 0).text = "Hạng mục"
    t.cell(0, 1).text = "Quý 2"
    t.cell(0, 2).text = "Quý 3"
    t.cell(1, 0).text = "Doanh thu | tổng"
    t.cell(1, 1).text = "100"
    t.cell(1, 2).text = "130"
    a = t.cell(2, 0).merge(t.cell(2, 1))
    a.text = "Gộp hai ô"
    t.cell(2, 2).text = "7"
    d.save("vi_report.docx")


def vi_pptx():
    p = Presentation()
    layout = p.slide_layouts[1]
    s1 = p.slides.add_slide(layout)
    s1.shapes.title.text = "Kế hoạch triển khai"
    s1.placeholders[1].text = "Giai đoạn một: khảo sát\nGiai đoạn hai: thử nghiệm"
    s1.notes_slide.notes_text_frame.text = "Nhắc: nhấn mạnh ngân sách 120 triệu đồng."
    s2 = p.slides.add_slide(layout)
    s2.shapes.title.text = "Bảng chi phí"
    rows, cols = 3, 2
    tbl = s2.shapes.add_table(rows, cols, Inches(1), Inches(2), Inches(6), Inches(1.5)).table
    for r, (a, b) in enumerate([("Khoản", "Số tiền"), ("Thuê máy", "50"), ("Nhân sự", "70")]):
        tbl.cell(r, 0).text = a
        tbl.cell(r, 1).text = b
    s3 = p.slides.add_slide(layout)
    s3.shapes.title.text = "Slide ẩn"
    s3._element.set("show", "0")
    p.save("vi_deck.pptx")


LOREM = ("The quarterly report describes revenue, costs and the plan for next year. "
         "It contains enough plain text so that the converter treats it as a real text layer. ")


def text_pdf():
    c = canvas.Canvas("en_text.pdf", pagesize=A4)
    for page in (1, 2):
        c.setFont("Helvetica", 11)
        y = 800
        for i in range(8):
            c.drawString(50, y, f"Page {page} line {i + 1}: " + LOREM[:70])
            y -= 16
        c.showPage()
    c.save()


def scanned_pdf():
    img = Image.new("RGB", (300, 200), (230, 230, 230))
    buf = io.BytesIO()
    img.save(buf, "PNG")
    buf.seek(0)
    from reportlab.lib.utils import ImageReader

    c = canvas.Canvas("scanned.pdf", pagesize=A4)
    for _ in range(2):
        c.drawImage(ImageReader(buf), 50, 400, width=400, height=300)
        c.showPage()
    c.save()


def encrypted_pdf():
    enc = StandardEncryption("userpass", "ownerpass", canPrint=1)
    c = canvas.Canvas("encrypted.pdf", pagesize=A4, encrypt=enc)
    c.setFont("Helvetica", 11)
    for i in range(10):
        c.drawString(50, 800 - 16 * i, "Secret line %d: " % i + LOREM[:60])
    c.showPage()
    c.save()


if __name__ == "__main__":
    vi_docx()
    vi_pptx()
    text_pdf()
    scanned_pdf()
    encrypted_pdf()
