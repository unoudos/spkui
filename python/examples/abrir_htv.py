"""python abrir_htv.py app.htv   (también .spk o .wsk). Código Spork: necesita spork.exe en PATH o SPORK_EXE."""
import sys, vspk
sys.exit(vspk.open(sys.argv[1]))
