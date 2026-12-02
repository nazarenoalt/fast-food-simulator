# SPEC-021 · Objetivos y progresión

Estado: **Implementada (etapa 6b)**

## Objetivo

Darle a cada día una meta concreta y que vender y comprar mercadería haga crecer el puesto.
Sin permisos, inspecciones ni gastos de servicios: todo gira en torno a vender y abastecerse.

## Requisitos

### Objetivos del día
- **REQ-OBJ-01** Al arrancar la partida y a cada 00:00 se sortean **3 objetivos** de
  `godot/data/objetivos.ron`, sin repetir el tipo. Si uno pide un producto, ese producto tiene
  que estar en el menú del carrito (REQ-CLI-04).
- **REQ-OBJ-02** Tipos (cada uno con su meta N):
  - **Vender**: N productos (o N de un producto dado).
  - **Facturar**: $N en ventas del día (precio más propina, lo que entra a la caja).
  - **Bien atendidos**: N clientes que dan 4 estrellas o más.
  - **Vuelto justo**: N veces el vuelto exacto (SPEC-020).
  - **Abastecerse**: N compras al proveedor (SPEC-011).
  - **Sin enojados**: terminar el día sin clientes que se van enojados (se cumple a las
    00:00 si no hubo ninguno).
- **REQ-OBJ-03** Al cumplirse un objetivo se avisa y paga su premio: plata a la caja y
  experiencia. Cada uno se cumple una sola vez. A las 00:00 los que no se cumplieron se pierden.
- **REQ-OBJ-04** Los objetivos y su avance se ven siempre en pantalla, debajo de la caja
  (ej. "☐ Vender 15 panchos (7/15)", "☑ ..." cuando está cumplido).

### Progresión
- **REQ-OBJ-05** Experiencia: cada venta da 1 punto, y cada objetivo cumplido, lo que diga
  su premio.
- **REQ-OBJ-06** Nivel del puesto: arranca en 1; para pasar del nivel n al n+1 hacen falta
  `50 × n` puntos más (nivel 2 con 50, nivel 3 con 150, nivel 4 con 300…). Se muestra al lado
  de la reputación y se avisa al subir.
- **REQ-OBJ-07** Cada nivel por encima del 1 da 3% de descuento en el proveedor, hasta 24%
  (nivel 9). El panel del proveedor muestra los precios con el descuento.
- **REQ-OBJ-08** El resumen del día (REQ-ECO-05) dice cuántos objetivos se cumplieron.

## Criterios de aceptación

- **CA-OBJ-01** Arranco: veo 3 objetivos distintos y nivel 1.
- **CA-OBJ-02** Con "Vender 3 panchos", vendo tres: se marca cumplido y la caja sube el premio.
- **CA-OBJ-03** Llego a 50 puntos: paso a nivel 2 y el proveedor cobra 3% menos.

## Fuera de alcance

- Guardar la experiencia entre partidas (llega con SPEC-022).
- Desbloquear productos o accesorios por nivel, logros, rankings.
