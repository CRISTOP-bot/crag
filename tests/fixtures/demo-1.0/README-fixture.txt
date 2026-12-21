Fixture demo para tests de integracion de src (NO es un paquete de la distro).
Contiene un Makefile trivial que instala usr/bin/demo desde stage.
El tarball demo-1.0.tar.gz se genera en CI con tar+sha256sum y su hash se
inyecta en la receta de prueba en tiempo de ejecucion.
