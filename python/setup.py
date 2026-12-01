# La wheel lleva una librería nativa: se etiqueta por sistema (py3-none-<plataforma>) y no como "pura".
# En CI se fija SPKUI_PLAT (win_amd64, macosx_11_0_arm64, linux_x86_64...). En local, sin variable, usa la etiqueta por defecto.
import os
from setuptools import setup
from setuptools.dist import Distribution

class BinaryDistribution(Distribution):
    def has_ext_modules(self):
        return True

cmdclass = {}
try:
    from wheel.bdist_wheel import bdist_wheel as _bdist

    class bdist_wheel(_bdist):
        def finalize_options(self):
            super().finalize_options()
            self.root_is_pure = False

        def get_tag(self):
            plat = os.environ.get("SPKUI_PLAT")
            return ("py3", "none", plat) if plat else super().get_tag()

    cmdclass["bdist_wheel"] = bdist_wheel
except ImportError:
    pass

setup(distclass=BinaryDistribution, cmdclass=cmdclass)
