#!/bin/bash
# Script para generar artifacts del circuito AEGIS ZK
# Este script genera los artifacts necesarios para Noir.js WASM

set -e

echo "🔧 Generando artifacts para circuito AEGIS ZK..."

# Cambiar al directorio del circuito
cd "$(dirname "$0")"

# Verificar que nargo está instalado
if ! command -v nargo &> /dev/null; then
    echo "❌ Error: nargo no encontrado. Por favor instala Noir primero:"
    echo "   cargo install cargo-nargo"
    exit 1
fi

# Limpiar target anterior
echo "🧹 Limpiando directorio target..."
rm -rf target/prove_aegis_zk

# Verificar el circuito
echo "🔍 Verificando circuito con 'nargo check'..."
nargo check

# Ejecutar tests
echo "🧪 Ejecutando tests unitarios..."
nargo test

# Compilar circuito
echo "⚙️ Compilando circuito con 'nargo compile'..."
nargo compile

# Verificar que los artifacts se generaron
echo "📋 Verificando artifacts generados..."
ARTIFACTS=(
    "target/prove_aegis_zk/prove_aegis_zk.r1cs"
    "target/prove_aegis_zk/prove_aegis_zk.json"
    "target/prove_aegis_zk/ProverKey.dat"
    "target/prove_aegis_zk/VerifierKey.dat"
)

for artifact in "${ARTIFACTS[@]}"; do
    if [ -f "$artifact" ]; then
        SIZE=$(du -h "$artifact" | cut -f1)
        echo "  ✓ $artifact ($SIZE)"
    else
        echo "  ❌ $artifact no generado"
        exit 1
    fi
done

# Copiar artifacts a public/circuits/aegis-zk
echo "📋 Copiando artifacts a public/circuits/aegis-zk..."
mkdir -p ../../public/circuits/aegis-zk
cp target/prove_aegis_zk/*.json ../../public/circuits/aegis-zk/

# Generar proof de ejemplo (solo para testing)
echo "🧪 Generando proof de ejemplo..."
nargo prove

# Si se generó proof, verificarlo
if [ -f "target/prove_aegis_zk/proof.json" ]; then
    echo "🔐 Verificando proof..."
    nargo verify
fi

echo "✅ Artifacts generados exitosamente!"
echo ""
echo "📂 Artifacts disponibles en:"
echo "   - target/prove_aegis_zk/"
echo "   - public/circuits/aegis-zk/"

# Mostrar checksums para verificación
echo ""
echo "🔒 Checksums SHA256:"
sha256sum target/prove_aegis_zk/*.json 2>/dev/null || echo "   (JSON artifact available)"

# Información para integración con frontend
echo ""
echo "🔗 Integración con frontend:"
echo "   El archivo public/circuits/aegis-zk/prove_aegis_zk.json"
echo "   debe ser accesible en: http://localhost:3000/circuits/aegis-zk/prove_aegis_zk.json"
