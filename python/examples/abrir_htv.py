import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'src'))   # usar el vspk del repo sin instalar
"""python abrir_htv.py app.htv   (también .spk o .wsk). Código Spork: necesita spork.exe en PATH o SPORK_EXE."""
import sys, vspk
sys.exit(vspk.open(sys.argv[1]))
