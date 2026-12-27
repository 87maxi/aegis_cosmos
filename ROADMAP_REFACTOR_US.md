# 🎨 Roadmap de Refactorización UI/UX: AEGIS COSMOS
## Diseño de Interfaz Institucional para Motor de Identidad Web3

**Versión del Documento:** 1.0.0  
**Fecha:** 27 de Diciembre de 2026  
**Alcance:** Frontend Next.js del repositorio `aegis_cosmos`  
**Objetivo:** Transformar la UI/UX en una experiencia institucional de clase mundial que refleje la seriedad y seguridad del sistema de identidad

---

## 📑 Tabla de Contenidos

1. [Contexto y Análisis del Estado Actual](#1-contexto-y-análisis-del-estado-actual)
2. [Arquitectura de Información Propuesta](#2-arquitectura-de-información-propuesta)
3. [Principios de Diseño](#3-principios-de-diseño)
4. [Design System y Component Library](#4-design-system-y-component-library)
5. [Roadmap por Fases](#5-roadmap-por-fases)
   - Fase 0: Auditoría UX y Research
   - Fase 1: Design System y Tokens
   - Fase 2: Layout Shell y Navegación
   - Fase 3: Dashboard y Data Visualization
   - Fase 4: Flujos de Identidad
   - Fase 5: Flujos de Compliance y Privacidad
   - Fase 6: Gobernanza y Operaciones
   - Fase 7: Accesibilidad y Performance
   - Fase 8: Documentación y Handoff
6. [Secciones del Sistema - Detalle Funcional](#6-secciones-del-sistema---detalle-funcional)
7. [Stack Tecnológico Recomendado](#7-stack-tecnológico-recomendado)
8. [Criterios de Aceptación Globales](#8-criterios-de-aceptación-globales)
9. [Métricas de Éxito UX](#9-métricas-de-éxito-ux)
10. [Gestión de Riesgos](#10-gestión-de-riesgos)

---

## 1. Contexto y Análisis del Estado Actual

### 1.1 Contexto del Producto

**AEGIS COSMOS** es un motor de identidad institucional que opera como un "Web3 OAuth2". Su audiencia objetivo NO es el usuario retail de cripto, sino:

- **Compliance Officers** de instituciones financieras
- **Auditores** que verifican estados de cumplimiento
- **Administradores** de la red de identidad
- **Desarrolladores** que integran con la API
- **Validadores** que operan nodos de la red

### 1.2 Análisis del Estado Actual (Post-Eliminación RWA)

Tras la eliminación del contrato RWA, el frontend actual probablemente presenta:

| Problema | Impacto | Severidad |
|----------|---------|-----------|
| Navegación con entradas obsoletas a RWA | Confusión del usuario | 🔴 Alta |
| Falta de design system coherente | Inconsistencia visual | 🟡 Media |
| Dashboard genérico sin foco institucional | No comunica valor del producto | 🟡 Media |
| Flujos de KYC/AML poco claros | Usuarios no entienden el proceso | 🔴 Alta |
| Sin onboarding para nuevos usuarios | Alta tasa de abandono inicial | 🟡 Media |
| Falta de feedback en operaciones blockchain | Usuarios no saben si sus tx fueron exitosas | 🔴 Alta |
| Sin dark mode | Fatiga visual en uso prolongado | 🟢 Baja |
| Accesibilidad no verificada | Exclusión de usuarios | 🟡 Media |

### 1.3 Oportunidades de Mejora

- **Posicionamiento visual** como producto institucional serio (tipo Stripe Dashboard, Linear, Vercel)
- **Claridad narrativa** en los flujos de compliance
- **Data visualization** de alto nivel para métricas de red
- **Experiencia developer-first** para integración con APIs
- **Confianza visual** mediante diseño sobrio y profesional

---

## 2. Arquitectura de Información Propuesta

### 2.1 Estructura de Navegación Principal

```
AEGIS COSMOS
│
├── 🏠 Overview (Dashboard)
│   ├── Métricas de red
│   ├── Actividad reciente
│   └── Estado del sistema
│
├── 🆔 Identity
│   ├── Directory (Lista de identidades)
│   ├── Register (Registro de nueva identidad)
│   ├── Profiles (Perfiles DID detallados)
│   └── Verification Levels (Niveles de verificación)
│
├── 📜 Credentials
│   ├── Issued Credentials (Credenciales emitidas)
│   ├── Issue New (Emitir nueva credencial)
│   ├── Revocation Registry (Lista de revocación)
│   └── Templates (Plantillas de credenciales)
│
├── 🔐 Privacy & ZK
│   ├── Proof Generator (Generar pruebas ZK)
│   ├── Proof Verifier (Verificar pruebas)
│   ├── Nullifier Registry (Nullifiers registrados)
│   └── PII Vault (Gestión de datos cifrados)
│
├── 🌳 Merkle Anchors
│   ├── Current Root (Root actual)
│   ├── History (Historial de roots)
│   ├── Proof Explorer (Explorador de pruebas de inclusión)
│   └── Sync Status (Estado de sincronización cross-chain)
│
├── 🏛️ Governance
│   ├── Proposals (Propuestas activas)
│   ├── Voting (Votaciones en curso)
│   ├── History (Propuestas ejecutadas)
│   └── Parameters (Parámetros de red)
│
├── 🔌 Integrations
│   ├── API Keys (Claves de API)
│   ├── Webhooks (Configuración de webhooks)
│   ├── Connected Chains (Cadenas conectadas vía IBC)
│   └── Developer Docs (Documentación para devs)
│
└── ⚙️ Settings
    ├── Network (Configuración de red)
    ├── Security (Seguridad y roles)
    ├── Audit Logs (Logs de auditoría)
    └── Preferences (Preferencias del usuario)
```

### 2.2 Jerarquía de Información (Prioridad Visual)

```
┌─────────────────────────────────────────────────────────────┐
│  NIVEL 1: Identidad y Compliance (Core del producto)        │
│  → Identity, Credentials, Privacy & ZK                      │
├─────────────────────────────────────────────────────────────┤
│  NIVEL 2: Infraestructura (Soporte del core)                │
│  → Merkle Anchors, Governance, Integrations                 │
├─────────────────────────────────────────────────────────────┤
│  NIVEL 3: Operaciones (Administración)                      │
│  → Overview, Settings                                       │
└─────────────────────────────────────────────────────────────┘
```

---

## 3. Principios de Diseño

### 3.1 Principios Fundamentales

| Principio | Descripción | Aplicación |
|-----------|-------------|------------|
| **Institutional First** | Diseño que transmite seriedad y confianza institucional | Tipografía sobria, paleta contenida, espaciado generoso |
| **Clarity over Decoration** | La claridad informativa prima sobre la estética decorativa | Sin gradientes innecesarios, iconografía funcional |
| **Progressive Disclosure** | Mostrar información compleja en capas sucesivas | Wizards para flujos KYC, tooltips contextuales |
| **Feedback Always** | Cada acción del usuario debe tener respuesta visual inmediata | Toasts, skeleton loaders, estados de transacción |
| **Security by Design** | El diseño debe comunicar seguridad en cada interacción | Indicadores visuales de verificación, confirmaciones explícitas |
| **Developer Friendly** | La UI debe ser útil tanto para usuarios finales como para devs | Code snippets, API references integradas |

### 3.2 Referentes de Diseño (Benchmark)

| Producto | Qué adoptar |
|----------|-------------|
| **Stripe Dashboard** | Claridad en data tables, estructura de settings |
| **Linear** | Velocidad percibida, atajos de teclado, minimalismo |
| **Vercel Dashboard** | Deployment status, logs, developer experience |
| **Chainalysis Reactor** | Visualización de flujos blockchain, compliance |
| **Fireblocks** | Institutional custody UI, security indicators |
| **Notion** | Jerarquía de información, navegación lateral |

### 3.3 Anti-Patrones a Evitar

- ❌ Estética "crypto bro" (gradientes neón, animaciones excesivas)
- ❌ Sobrecarga de información en una sola pantalla
- ❌ Modales para operaciones críticas sin confirmación
- ❌ Estados vacíos sin guía de acción
- ❌ Iconografía inconsistente entre secciones
- ❌ Falta de breadcrumbs en flujos profundos
- ❌ Errores técnicos visibles al usuario final

---

## 4. Design System y Component Library

### 4.1 Paleta de Colores Propuesta

```typescript
// tokens/colors.ts
export const colors = {
  // Brand - Sobrio, institucional
  brand: {
    50:  '#E6EAF0',
    100: '#C2CBE0',
    200: '#9EACC9',
    300: '#7A8DB3',
    400: '#56709C',
    500: '#3A5478',  // Primary
    600: '#2E4360',
    700: '#223248',
    800: '#162130',
    900: '#0A1018',
  },
  
  // Semantic - Estados del sistema
  semantic: {
    success: { light: '#D1FAE5', DEFAULT: '#10B981', dark: '#047857' },
    warning: { light: '#FEF3C7', DEFAULT: '#F59E0B', dark: '#B45309' },
    error:   { light: '#FEE2E2', DEFAULT: '#EF4444', dark: '#B91C1C' },
    info:    { light: '#DBEAFE', DEFAULT: '#3B82F6', dark: '#1D4ED8' },
  },
  
  // Neutral - UI base
  neutral: {
    0:   '#FFFFFF',
    50:  '#F9FAFB',
    100: '#F3F4F6',
    200: '#E5E7EB',
    300: '#D1D5DB',
    400: '#9CA3AF',
    500: '#6B7280',
    600: '#4B5563',
    700: '#374151',
    800: '#1F2937',
    900: '#111827',
    950: '#030712',
  },
  
  // Compliance - Específicos del dominio
  compliance: {
    verified:    '#10B981',  // KYC/AML aprobado
    pending:     '#F59E0B',  // En revisión
    revoked:     '#EF4444',  // Revocado
    unverified:  '#9CA3AF',  // No verificado
    institutional: '#3A5478', // Nivel institucional
  },
};
```

### 4.2 Tipografía

```typescript
// tokens/typography.ts
export const typography = {
  fontFamily: {
    sans:  ['Inter', 'system-ui', 'sans-serif'],      // UI general
    mono:  ['JetBrains Mono', 'Fira Code', 'monospace'], // Código, hashes, addresses
    display: ['Inter', 'sans-serif'],                  // Headings
  },
  
  fontSize: {
    xs:   ['0.75rem',  { lineHeight: '1rem' }],      // 12px - Labels, captions
    sm:   ['0.875rem', { lineHeight: '1.25rem' }],   // 14px - Body small
    base: ['1rem',     { lineHeight: '1.5rem' }],    // 16px - Body
    lg:   ['1.125rem', { lineHeight: '1.75rem' }],   // 18px - Lead
    xl:   ['1.25rem',  { lineHeight: '1.75rem' }],   // 20px - H4
    '2xl':['1.5rem',   { lineHeight: '2rem' }],      // 24px - H3
    '3xl':['1.875rem', { lineHeight: '2.25rem' }],   // 30px - H2
    '4xl':['2.25rem',  { lineHeight: '2.5rem' }],    // 36px - H1
  },
  
  fontWeight: {
    normal:   '400',
    medium:   '500',
    semibold: '600',
    bold:     '700',
  },
};
```

### 4.3 Espaciado y Grid

```typescript
// tokens/spacing.ts
export const spacing = {
  // Base unit: 4px
  0:   '0',
  0.5: '0.125rem',  // 2px
  1:   '0.25rem',   // 4px
  1.5: '0.375rem',  // 6px
  2:   '0.5rem',    // 8px
  2.5: '0.625rem',  // 10px
  3:   '0.75rem',   // 12px
  4:   '1rem',      // 16px
  5:   '1.25rem',   // 20px
  6:   '1.5rem',    // 24px
  8:   '2rem',      // 32px
  10:  '2.5rem',    // 40px
  12:  '3rem',      // 48px
  16:  '4rem',      // 64px
  20:  '5rem',      // 80px
};

// Layout
export const layout = {
  sidebar: {
    collapsed: '64px',
    expanded:  '256px',
  },
  header: {
    height: '64px',
  },
  content: {
    maxWidth: '1440px',
    padding:  '24px',
  },
};
```

### 4.4 Componentes Core del Design System

```
components/
├── primitives/           # Componentes atómicos
│   ├── Button/
│   ├── Input/
│   ├── Select/
│   ├── Checkbox/
│   ├── Radio/
│   ├── Switch/
│   ├── Badge/
│   ├── Tag/
│   ├── Avatar/
│   ├── Icon/
│   └── Tooltip/
│
├── data-display/         # Visualización de datos
│   ├── DataTable/
│   ├── StatCard/
│   ├── MetricChart/
│   ├── HashDisplay/      # Para addresses, hashes con copy
│   ├── StatusIndicator/  # Verified, Pending, Revoked
│   ├── Timeline/
│   └── JsonViewer/       # Para VCs y proofs
│
├── feedback/             # Feedback al usuario
│   ├── Toast/
│   ├── Alert/
│   ├── Modal/
│   ├── Drawer/
│   ├── Skeleton/
│   ├── ProgressBar/
│   └── TransactionStatus/ # Estados de tx blockchain
│
├── navigation/           # Navegación
│   ├── Sidebar/
│   ├── Breadcrumbs/
│   ├── Tabs/
│   ├── Pagination/
│   ├── CommandPalette/   # Cmd+K
│   └── SearchBar/
│
├── forms/                # Formularios
│   ├── Form/
│   ├── FormField/
│   ├── Wizard/           # Para flujos multi-paso
│   ├── FileUpload/       # Para documentos KYC
│   └── DateRangePicker/
│
└── domain-specific/      # Específicos del dominio AEGIS
    ├── CredentialCard/   # Visualización de VC
    ├── DidDisplay/       # DID con copy y QR
    ├── ComplianceBadge/  # KYC/AML status
    ├── MerkleTreeViz/    # Visualización de Merkle Tree
    ├── ZkProofBuilder/   # Constructor de pruebas ZK
    ├── GovernanceCard/   # Propuesta de gobernanza
    └── ChainSyncStatus/  # Estado de sincronización IBC
```

---

## 5. Roadmap por Fases

### 🏁 FASE 0: Auditoría UX y Research

**Duración:** 1 semana  
**Objetivo:** Comprender el estado actual, usuarios y definir métricas de éxito.

#### 5.0.1 Auditoría Heurística del Frontend Actual

**Actividades:**
- Evaluar cada pantalla actual contra los 10 heurísticos de Nielsen
- Documentar capturas de pantalla de todos los flujos existentes
- Identificar patrones inconsistentes
- Mapear todos los puntos de dolor del usuario

**Entregables:**
- Documento `docs/ux/audit-current-state.md`
- Screenshots anotados de todas las pantallas
- Lista priorizada de problemas UX (P0, P1, P2)

**Criterios de Aceptación:**
- [ ] Auditoría heurística completada para todas las pantallas existentes
- [ ] Al menos 20 problemas UX identificados y categorizados
- [ ] Documento de auditoría revisado por 2 stakeholders
- [ ] Lista de problemas priorizada con impacto/esfuerzo

#### 5.0.2 Research de Usuarios

**Actividades:**
- Entrevistas con 3-5 usuarios objetivo (Compliance Officers, Devs)
- Análisis de productos competidores (Chainalysis, Fireblocks, Notion)
- Definición de personas y jobs-to-be-done

**Entregables:**
- Documento `docs/ux/user-research.md`
- 3 personas definidas con sus necesidades
- Job stories mapeadas

**Criterios de Aceptación:**
- [ ] Al menos 3 entrevistas con usuarios realizadas
- [ ] 3 personas documentadas con citas textuales
- [ ] Jobs-to-be-done mapeadas para cada persona
- [ ] Insights clave documentados y compartidos con el equipo

#### 5.0.3 Definición de Métricas de Éxito UX

**Métricas a establecer:**

| Métrica | Objetivo | Método de Medición |
|---------|----------|-------------------|
| **Task Success Rate** | > 90% | Tests de usabilidad |
| **Time on Task** | -30% vs actual | Analytics |
| **Error Rate** | < 2% | Logs de errores |
| **System Usability Scale (SUS)** | > 80 | Encuestas post-uso |
| **Net Promoter Score (NPS)** | > 50 | Encuestas trimestrales |
| **Feature Adoption** | > 70% en 30 días | Analytics |
| **Support Tickets** | -40% vs actual | Zendesk/Intercom |

**Criterios de Aceptación:**
- [ ] 7 métricas UX definidas con baseline actual
- [ ] Objetivos SMART establecidos para cada métrica
- [ ] Herramientas de medición seleccionadas e integradas
- [ ] Dashboard de métricas UX creado

---

### 🎨 FASE 1: Design System y Tokens

**Duración:** 2 semanas  
**Dependencias:** Fase 0 completada  
**Objetivo:** Establecer los fundamentos visuales y la librería de componentes.

#### 5.1.1 Configuración del Design System

**Stack recomendado:**
- **Tailwind CSS** como framework CSS base
- **Radix UI** o **shadcn/ui** como base de componentes accesibles
- **Framer Motion** para animaciones sutiles
- **Lucide React** para iconografía consistente
- **Storybook** para documentación de componentes

**Estructura propuesta:**

```
frontend/aegis-web/
├── src/
│   ├── design-system/
│   │   ├── tokens/
│   │   │   ├── colors.ts
│   │   │   ├── typography.ts
│   │   │   ├── spacing.ts
│   │   │   ├── shadows.ts
│   │   │   └── breakpoints.ts
│   │   ├── components/
│   │   │   ├── primitives/
│   │   │   ├── data-display/
│   │   │   ├── feedback/
│   │   │   ├── navigation/
│   │   │   ├── forms/
│   │   │   └── domain-specific/
│   │   ├── hooks/
│   │   │   ├── useTheme.ts
│   │   │   ├── useToast.ts
│   │   │   └── useMediaQuery.ts
│   │   └── utils/
│   │       ├── cn.ts (clsx + tailwind-merge)
│   │       └── formatHash.ts
│   └── ...
├── .storybook/
├── tailwind.config.ts
└── storybook-static/
```

**Criterios de Aceptación:**
- [ ] Tailwind configurado con tokens personalizados
- [ ] Storybook instalado y corriendo en `localhost:6006`
- [ ] Sistema de temas (light/dark) implementado
- [ ] Utilidad `cn()` para composición de clases configurada

#### 5.1.2 Implementación de Componentes Primitivos

**Componentes a implementar (en orden de prioridad):**

1. **Button** (variantes: primary, secondary, ghost, danger; tamaños: sm, md, lg; estados: default, hover, active, disabled, loading)
2. **Input** (variantes: text, password, number, search; estados: default, focus, error, disabled)
3. **Select** (con búsqueda, multi-select, grupos)
4. **Badge** (variantes: success, warning, error, info, neutral)
5. **Card** (variantes: default, interactive, elevated)
6. **Modal** (con focus trap, scroll lock, animaciones)
7. **Toast** (posiciones, tipos, auto-dismiss)
8. **Tooltip** (posiciones, delays, contenido rico)
9. **Avatar** (con fallback, estados online/offline)
10. **Icon** (wrapper de Lucide con tamaños consistentes)

**Criterios de Aceptación por componente:**
- [ ] Implementado con TypeScript estricto
- [ ] Props documentadas en Storybook
- [ ] Todos los estados visuales cubiertos
- [ ] Accesibilidad WCAG 2.1 AA verificada
- [ ] Responsive en mobile/tablet/desktop
- [ ] Soporta dark mode
- [ ] Tests de componentes (React Testing Library)
- [ ] Storybook stories con ejemplos de uso

#### 5.1.3 Componentes de Visualización de Datos

**Componentes específicos para datos blockchain:**

```typescript
// HashDisplay - Para mostrar addresses y hashes
<HashDisplay 
  value="cosmos1abc123..." 
  truncate={true}
  showCopy={true}
  explorerUrl="https://mintscan.io/..."
/>

// StatusIndicator - Para estados de compliance
<StatusIndicator 
  status="verified" 
  label="KYC Approved"
  tooltip="Verified on 2026-12-20"
/>

// TransactionStatus - Para tracking de tx
<TransactionStatus 
  txHash="0x..."
  status="pending"
  confirmations={3}
  requiredConfirmations={6}
/>
```

**Criterios de Aceptación:**
- [ ] `HashDisplay` trunca correctamente y permite copiar
- [ ] `StatusIndicator` soporta todos los estados de compliance
- [ ] `TransactionStatus` muestra progreso de confirmaciones
- [ ] Todos los componentes tienen loading states
- [ ] Todos los componentes tienen error states
- [ ] Integración con el explorador de bloques configurada

#### 5.1.4 Componentes Domain-Specific

**Componentes específicos del dominio AEGIS:**

```typescript
// CredentialCard - Visualización de Verifiable Credential
<CredentialCard 
  credential={vc}
  showProof={true}
  onRevoke={() => handleRevoke(vc.id)}
/>

// DidDisplay - DID con QR y copy
<DidDisplay 
  did="did:web:aegis.network:user:123"
  showQR={true}
  copyable={true}
/>

// ComplianceBadge - Badge de estado KYC/AML
<ComplianceBadge 
  kycStatus="verified"
  amlStatus="verified"
  expiryDate="2027-12-20"
/>

// MerkleTreeViz - Visualización interactiva de Merkle Tree
<MerkleTreeViz 
  root="0xabc..."
  leaves={1000}
  highlightedLeaf={selectedWallet}
/>

// ZkProofBuilder - Wizard para generar pruebas ZK
<ZkProofBuilder 
  circuitType="kyc-inclusion"
  onComplete={(proof) => handleSubmit(proof)}
/>
```

**Criterios de Aceptación:**
- [ ] `CredentialCard` renderiza VCs en formato legible
- [ ] `DidDisplay` genera QR codes scaneables
- [ ] `ComplianceBadge` muestra expiración con countdown visual
- [ ] `MerkleTreeViz` es interactivo (zoom, pan, highlight)
- [ ] `ZkProofBuilder` guía al usuario paso a paso
- [ ] Todos los componentes tienen documentación en Storybook

---

### 🏗️ FASE 2: Layout Shell y Navegación

**Duración:** 1 semana  
**Dependencias:** Fase 1 completada  
**Objetivo:** Construir el shell de la aplicación con navegación institucional.

#### 5.2.1 Layout Principal

**Estructura del layout:**

```
┌─────────────────────────────────────────────────────────────┐
│  TopBar (64px)                                              │
│  [Logo] [Search ⌘K]                    [Network] [User] ⚙️  │
├──────────┬──────────────────────────────────────────────────┤
│          │                                                  │
│ Sidebar  │  Breadcrumbs                                     │
│ (256px)  │  ──────────────────────────────────────────────  │
│          │                                                  │
│ [Overview│  Page Content                                    │
│  Identity│                                                  │
│  Creds   │  [Main content area with max-width 1440px]       │
│  Privacy │                                                  │
│  Merkle  │                                                  │
│  Gov     │                                                  │
│  Integr. │                                                  │
│  Settings│                                                  │
│          │                                                  │
│          │                                                  │
│ ──────── │                                                  │
│ [Collapse│                                                  │
│  Theme   │                                                  │
│  Help    │                                                  │
└──────────┴──────────────────────────────────────────────────┘
```

**Características del layout:**
- Sidebar colapsable (256px → 64px)
- TopBar con búsqueda global (Cmd+K)
- Breadcrumbs contextuales
- Content area con max-width para legibilidad
- Footer de sidebar con acciones rápidas

**Criterios de Aceptación:**
- [ ] Layout responsive (mobile, tablet, desktop)
- [ ] Sidebar colapsable con persistencia en localStorage
- [ ] TopBar con búsqueda global funcional
- [ ] Breadcrumbs dinámicos según ruta
- [ ] Transiciones suaves entre estados
- [ ] Accesible con teclado (tab order, focus management)

#### 5.2.2 Sistema de Navegación

**Sidebar con secciones agrupadas:**

```typescript
const navigation = [
  {
    group: 'Core',
    items: [
      { name: 'Overview', href: '/', icon: HomeIcon },
      { name: 'Identity', href: '/identity', icon: UserIcon, badge: '142' },
      { name: 'Credentials', href: '/credentials', icon: DocumentIcon },
      { name: 'Privacy & ZK', href: '/privacy', icon: ShieldIcon },
    ],
  },
  {
    group: 'Infrastructure',
    items: [
      { name: 'Merkle Anchors', href: '/merkle', icon: GitBranchIcon },
      { name: 'Governance', href: '/governance', icon: ScaleIcon, badge: '2 active' },
      { name: 'Integrations', href: '/integrations', icon: PlugIcon },
    ],
  },
  {
    group: 'System',
    items: [
      { name: 'Settings', href: '/settings', icon: CogIcon },
      { name: 'Audit Logs', href: '/audit', icon: ClipboardIcon },
    ],
  },
];
```

**Características:**
- Grupos colapsables
- Badges para contadores (identidades, propuestas activas)
- Indicador de ruta activa
- Tooltips en modo colapsado
- Atajos de teclado (1-9 para navegación rápida)

**Criterios de Aceptación:**
- [ ] Navegación refleja la arquitectura de información definida
- [ ] Badges muestran contadores en tiempo real (vía WebSocket o polling)
- [ ] Indicador visual de ruta activa
- [ ] Tooltips en modo colapsado
- [ ] Atajos de teclado funcionales
- [ ] Persistencia del estado de grupos colapsados

#### 5.2.3 Command Palette (Cmd+K)

**Funcionalidad:**
- Búsqueda global en toda la aplicación
- Acceso rápido a acciones (nueva identidad, emitir credencial, etc.)
- Navegación a cualquier sección
- Búsqueda en datos (identidades, credenciales, propuestas)

**Implementación:**
- Basado en `cmdk` o similar
- Indexación de rutas, acciones y datos
- Resultados rankeados por relevancia
- Atajos visibles en resultados

**Criterios de Aceptación:**
- [ ] Cmd+K abre command palette desde cualquier lugar
- [ ] Búsqueda fuzzy funcional
- [ ] Resultados categorizados (Navigation, Actions, Data)
- [ ] Atajos de teclado visibles
- [ ] Navegación con flechas y Enter
- [ ] Cierra con Escape
- [ ] Rendimiento < 100ms en búsqueda

#### 5.2.4 Sistema de Rutas

**Estructura de rutas (Next.js App Router):**

```
src/app/
├── (auth)/
│   ├── login/
│   └── layout.tsx
│
├── (dashboard)/
│   ├── layout.tsx (Sidebar + TopBar)
│   ├── page.tsx (Overview)
│   │
│   ├── identity/
│   │   ├── page.tsx (Directory)
│   │   ├── register/page.tsx
│   │   ├── [did]/page.tsx (Profile detail)
│   │   └── verification-levels/page.tsx
│   │
│   ├── credentials/
│   │   ├── page.tsx (List)
│   │   ├── issue/page.tsx (Wizard)
│   │   ├── [id]/page.tsx (Detail)
│   │   ├── revocation/page.tsx
│   │   └── templates/page.tsx
│   │
│   ├── privacy/
│   │   ├── page.tsx (Overview)
│   │   ├── generate-proof/page.tsx
│   │   ├── verify-proof/page.tsx
│   │   ├── nullifiers/page.tsx
│   │   └── pii-vault/page.tsx
│   │
│   ├── merkle/
│   │   ├── page.tsx (Current root)
│   │   ├── history/page.tsx
│   │   ├── explorer/page.tsx
│   │   └── sync-status/page.tsx
│   │
│   ├── governance/
│   │   ├── page.tsx (Proposals)
│   │   ├── [id]/page.tsx (Proposal detail)
│   │   ├── create/page.tsx
│   │   └── parameters/page.tsx
│   │
│   ├── integrations/
│   │   ├── page.tsx (Overview)
│   │   ├── api-keys/page.tsx
│   │   ├── webhooks/page.tsx
│   │   ├── chains/page.tsx
│   │   └── docs/page.tsx
│   │
│   └── settings/
│       ├── page.tsx
│       ├── network/page.tsx
│       ├── security/page.tsx
│       ├── audit-logs/page.tsx
│       └── preferences/page.tsx
│
└── layout.tsx (Root)
```

**Criterios de Aceptación:**
- [ ] Todas las rutas definidas en la arquitectura implementadas
- [ ] Loading states en cada ruta (Suspense boundaries)
- [ ] Error boundaries con UI de error amigable
- [ ] Not found pages personalizadas
- [ ] Redirects configurados para rutas obsoletas
- [ ] SEO metadata en cada página

---

### 📊 FASE 3: Dashboard y Data Visualization

**Duración:** 2 semanas  
**Dependencias:** Fase 2 completada  
**Objetivo:** Crear un dashboard que comunique el estado de la red de identidad.

#### 5.3.1 Overview Dashboard

**Secciones del dashboard:**

```
┌─────────────────────────────────────────────────────────────┐
│  Welcome Header                                             │
│  "Good morning, Compliance Team"  [Date] [Network Status]   │
├─────────────────────────────────────────────────────────────┤
│  Key Metrics (6 cards)                                      │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐          │
│  │Identities│ │Credentials│ │ZK Proofs│ │Merkle   │          │
│  │  1,242  │ │  3,891  │ │  12,456 │ │Root     │          │
│  │  +12%   │ │  +8%    │ │  +23%   │ │0xabc... │          │
│  └─────────┘ └─────────┘ └─────────┘ └─────────┘          │
│  ┌─────────┐ ┌─────────┐                                  │
│  │Active   │ │Revoked  │                                  │
│  │Proposals│ │Credentials│                                │
│  │   2     │ │   47    │                                  │
│  └─────────┘ └─────────┘                                  │
├─────────────────────────────────────────────────────────────┤
│  Activity Chart (últimos 30 días)                           │
│  [Line chart: Identidades registradas vs Credenciales emitidas] │
├─────────────────────────────────────────────────────────────┤
│  Recent Activity Feed                                       │
│  • Identity registered: did:web:... (2 min ago)             │
│  • Credential issued: VC-12345 (5 min ago)                  │
│  • ZK Proof verified: Proof-789 (12 min ago)                │
│  • Merkle Root updated: 0xabc... (1 hour ago)               │
│  • Proposal created: Update KYC params (2 hours ago)        │
├─────────────────────────────────────────────────────────────┤
│  System Health                                              │
│  [Node Status] [IBC Channels] [Gas Usage] [Block Time]      │
└─────────────────────────────────────────────────────────────┘
```

**Componentes a implementar:**

1. **StatCard** - Tarjeta de métrica con:
   - Valor principal (grande)
   - Tendencia (%, flecha up/down)
   - Sparkline mini (últimos 7 días)
   - Tooltip con contexto al hover

2. **ActivityChart** - Gráfico de líneas con:
   - Múltiples series (identidades, credenciales, proofs)
   - Tooltip interactivo
   - Selector de rango (7d, 30d, 90d, 1y)
   - Export a CSV/PNG

3. **ActivityFeed** - Timeline de eventos con:
   - Iconos por tipo de evento
   - Timestamps relativos (hace 2 min)
   - Filtros por tipo
   - Infinite scroll
   - Links a detalles

4. **SystemHealth** - Panel de salud del sistema:
   - Indicadores de estado (green/yellow/red)
   - Métricas técnicas (block time, gas, peers)
   - Alertas activas

**Criterios de Aceptación:**
- [ ] Dashboard carga en < 2 segundos
- [ ] Métricas se actualizan en tiempo real (WebSocket o polling)
- [ ] Gráficos son interactivos (hover, zoom, filter)
- [ ] Activity feed muestra últimos 50 eventos
- [ ] System health refleja estado real de la cadena
- [ ] Responsive en mobile (stack vertical)
- [ ] Empty states con guía de acción
- [ ] Loading states con skeletons
- [ ] Error states con retry

#### 5.3.2 Data Visualization Library

**Librería recomendada:** `Recharts` o `Nivo` (basado en D3)

**Gráficos a implementar:**

| Tipo | Uso | Componente |
|------|-----|------------|
| Line chart | Evolución temporal | `TimeSeriesChart` |
| Bar chart | Comparación por categoría | `CategoryChart` |
| Pie/Donut | Distribución | `DistributionChart` |
| Area chart | Volumen acumulado | `VolumeChart` |
| Heatmap | Actividad por hora/día | `ActivityHeatmap` |
| Tree map | Jerarquías | `HierarchyChart` |

**Criterios de Aceptación:**
- [ ] Todos los gráficos son accesibles (ARIA labels, keyboard nav)
- [ ] Soportan dark mode
- [ ] Son responsivos
- [ ] Tienen tooltips informativos
- [ ] Permiten exportar datos
- [ ] Tienen loading states
- [ ] Manejan datos vacíos gracefully

---

### 🆔 FASE 4: Flujos de Identidad

**Duración:** 2 semanas  
**Dependencias:** Fase 2 completada  
**Objetivo:** Implementar los flujos completos de gestión de identidad.

#### 5.4.1 Directory de Identidades

**Funcionalidades:**
- Tabla con todas las identidades registradas
- Filtros avanzados (nivel de verificación, estado, fecha)
- Búsqueda por DID, wallet, metadata
- Ordenamiento por múltiples columnas
- Export a CSV
- Acciones rápidas por fila (ver detalle, suspender, revocar)

**Diseño de la tabla:**

```
┌─────────────────────────────────────────────────────────────┐
│  🔍 Search identities...           [Filters ▼] [Export]     │
├─────────────────────────────────────────────────────────────┤
│  DID              │ Wallet      │ Level        │ Status    │
├───────────────────┼─────────────┼──────────────┼───────────┤
│  did:web:aeg...   │ cosmos1...  │ Institutional│ ✅ Active │
│  did:web:aeg...   │ cosmos1...  │ Basic        │ ✅ Active │
│  did:web:aeg...   │ cosmos1...  │ Institutional│ ⚠️ Susp.  │
│  did:web:aeg...   │ cosmos1...  │ None         │ ❌ Revoked│
└─────────────────────────────────────────────────────────────┘
│  Showing 1-25 of 1,242 identities    [< 1 2 3 ... 50 >]    │
└─────────────────────────────────────────────────────────────┘
```

**Criterios de Aceptación:**
- [ ] Tabla soporta 10,000+ filas sin degradación
- [ ] Filtros combinables (AND/OR)
- [ ] Búsqueda fuzzy en todos los campos
- [ ] Ordenamiento multi-columna
- [ ] Export funcional (CSV, JSON)
- [ ] Acciones rápidas con confirmación
- [ ] Pagination con URL state
- [ ] Columnas configurables (show/hide)
- [ ] Responsive (mobile: vista en cards)

#### 5.4.2 Registro de Nueva Identidad (Wizard)

**Flujo en 4 pasos:**

```
Step 1: Basic Info
├── DID (auto-generated o custom)
├── Wallet address
└── Metadata (nombre legal, jurisdicción)

Step 2: Verification Level
├── None (sin verificación)
├── Basic (email + teléfono)
└── Institutional (documentos legales)

Step 3: Document Upload (si aplica)
├── KYC documents
├── Proof of address
└── Legal documents

Step 4: Review & Submit
├── Summary
├── Terms acceptance
└── Submit transaction
```

**Componentes clave:**
- `Wizard` con progress indicator
- `FileUpload` con drag & drop
- Validación en tiempo real
- Guardado de borradores
- Transacción blockchain con tracking

**Criterios de Aceptación:**
- [ ] Wizard guía al usuario paso a paso
- [ ] Progress indicator muestra avance
- [ ] Validación en cada paso antes de continuar
- [ ] File upload soporta múltiples formatos (PDF, JPG, PNG)
- [ ] Validación de archivos (tamaño, tipo, virus scan)
- [ ] Borradores guardados automáticamente
- [ ] Transacción blockchain con feedback visual
- [ ] Redirección al detalle tras éxito

#### 5.4.3 Perfil de Identidad (Detalle)

**Estructura del perfil:**

```
┌─────────────────────────────────────────────────────────────┐
│  [Avatar] did:web:aegis.network:user:123                    │
│  Wallet: cosmos1abc... [Copy] [Explorer]                    │
│  Status: ✅ Active  |  Level: 🏢 Institutional              │
├─────────────────────────────────────────────────────────────┤
│  [Overview] [Credentials] [Activity] [Settings]             │
├─────────────────────────────────────────────────────────────┤
│  Overview Tab:                                              │
│  ┌─────────────────────┐  ┌─────────────────────┐          │
│  │ Verification Status │  │ Metadata            │          │
│  │ KYC: ✅ (exp 2027)  │  │ Jurisdiction: AR    │          │
│  │ AML: ✅ (exp 2027)  │  │ Entity Type: Corp   │          │
│  └─────────────────────┘  └─────────────────────┘          │
│                                                             │
│  ┌─────────────────────────────────────────────────────┐   │
│  │ Activity Timeline                                   │   │
│  │ • Credential issued (2 days ago)                    │   │
│  │ • KYC verified (1 month ago)                        │   │
│  │ • Identity registered (2 months ago)                │   │
│  └─────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

**Criterios de Aceptación:**
- [ ] Perfil muestra toda la información relevante
- [ ] Tabs organizan información por contexto
- [ ] Timeline muestra historial completo
- [ ] Acciones disponibles (editar, suspender, revocar)
- [ ] Links a credenciales asociadas
- [ ] Export de perfil a PDF
- [ ] Compartir perfil (link público opcional)

---

### 🔐 FASE 5: Flujos de Compliance y Privacidad

**Duración:** 2 semanas  
**Dependencias:** Fases 1-2 completadas  
**Objetivo:** Implementar los flujos de emisión de credenciales, ZK proofs y PII vault.

#### 5.5.1 Emisión de Credenciales

**Flujo de emisión:**

```
┌─────────────────────────────────────────────────────────────┐
│  Issue New Credential                                       │
├─────────────────────────────────────────────────────────────┤
│  Step 1: Select Template                                    │
│  ○ KYC Basic Credential                                     │
│  ● KYC Institutional Credential                             │
│  ○ AML Screening Credential                                 │
│  ○ Custom Credential                                        │
├─────────────────────────────────────────────────────────────┤
│  Step 2: Select Subject                                     │
│  🔍 Search identity by DID or wallet...                     │
│  [Selected: did:web:aegis.network:user:123]                 │
├─────────────────────────────────────────────────────────────┤
│  Step 3: Configure Credential                               │
│  • Expiration: [1 year ▼]                                   │
│  • Jurisdiction: [AR - Argentina ▼]                         │
│  • Additional claims:                                       │
│    - Entity Type: [Corporation ▼]                           │
│    - Registration Number: [12345678]                        │
├─────────────────────────────────────────────────────────────┤
│  Step 4: Review & Issue                                     │
│  [Preview of Verifiable Credential in JSON-LD]              │
│  [Issue Credential] button                                  │
└─────────────────────────────────────────────────────────────┘
```

**Criterios de Aceptación:**
- [ ] Templates predefinidos para casos comunes
- [ ] Búsqueda de sujetos con autocompletado
- [ ] Preview de la VC antes de emitir
- [ ] Validación de claims obligatorios
- [ ] Transacción blockchain con tracking
- [ ] Notificación al sujeto (si está configurado)
- [ ] Registro en audit log

#### 5.5.2 Generador de Pruebas ZK

**Interfaz del generador:**

```
┌─────────────────────────────────────────────────────────────┐
│  Generate Zero-Knowledge Proof                              │
├─────────────────────────────────────────────────────────────┤
│  Select Circuit:                                            │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐     │
│  │ KYC Inclusion│  │ Age Verify   │  │ Jurisdiction │     │
│  │              │  │              │  │              │     │
│  │ Prove you're │  │ Prove you're │  │ Prove you're │     │
│  │ in the root  │  │ over 18      │  │ from allowed │     │
│  │ without      │  │ without      │  │ jurisdiction │     │
│  │ revealing    │  │ revealing    │  │ without      │     │
│  │ who you are  │  │ your DOB     │  │ revealing    │     │
│  └──────────────┘  └──────────────┘  └──────────────┘     │
├─────────────────────────────────────────────────────────────┤
│  Configuration:                                             │
│  • Merkle Root: 0xabc... (current)                          │
│  • Your Position: Leaf #1234                                │
│  • Target Chain: Solana RWA                                 │
├─────────────────────────────────────────────────────────────┤
│  [Generate Proof] (takes ~10-30 seconds)                    │
│  ████████████████████░░░░░░░░░ 65%                          │
├─────────────────────────────────────────────────────────────┤
│  Proof Generated:                                           │
│  ┌─────────────────────────────────────────────────────┐   │
│  │ Proof: 0x1234...                                    │   │
│  │ Public Inputs: [0xabc..., 1234]                     │   │
│  │ Verification Key: v1.0                              │   │
│  └─────────────────────────────────────────────────────┘   │
│  [Copy] [Download] [Submit to Chain]                        │
└─────────────────────────────────────────────────────────────┘
```

**Criterios de Aceptación:**
- [ ] Selección visual de circuitos con explicaciones
- [ ] Progress bar durante generación
- [ ] Estimación de tiempo restante
- [ ] Manejo de errores (circuit inválido, inputs incorrectos)
- [ ] Proof descargable en formato estándar
- [ ] Opción de submit directo a la cadena
- [ ] Historial de proofs generadas

#### 5.5.3 PII Vault

**Interfaz del vault:**

```
┌─────────────────────────────────────────────────────────────┐
│  PII Vault                                                  │
│  🔒 Encrypted Storage (TEE Protected)                       │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────────────────────────────────────────────┐   │
│  │ Your Encrypted Data                                 │   │
│  │                                                     │   │
│  │ 📄 Personal Information       [Uploaded 2026-10-15] │   │
│  │    Size: 2.3 MB | Encrypted: AES-256-GCM            │   │
│  │    [View Access Log] [Request Decryption]            │   │
│  │                                                     │   │
│  │ 📄 KYC Documents              [Uploaded 2026-10-15] │   │
│  │    Size: 5.1 MB | Encrypted: AES-256-GCM            │   │
│  │    [View Access Log] [Request Decryption]            │   │
│  └─────────────────────────────────────────────────────┘   │
│                                                             │
│  Access Policies:                                           │
│  ┌─────────────────────────────────────────────────────┐   │
│  │ 🏛️ AEGIS Compliance Team    [Admin Only]    [Edit]  │   │
│  │ 🔍 External Auditor         [Time-Bound]    [Edit]  │   │
│  │ 👤 Yourself                 [Always]        [Edit]  │   │
│  └─────────────────────────────────────────────────────┘   │
│                                                             │
│  [Upload New Data] [Delete All Data]                        │
└─────────────────────────────────────────────────────────────┘
```

**Criterios de Aceptación:**
- [ ] Interfaz comunica claramente la encriptación
- [ ] Access policies configurables por el usuario
- [ ] Access log detallado (quién, cuándo, qué)
- [ ] Request decryption con workflow de aprobación
- [ ] Upload con encriptación client-side
- [ ] Delete con confirmación y audit trail
- [ ] Indicador visual de TEE status

---

### 🏛️ FASE 6: Gobernanza y Operaciones

**Duración:** 1.5 semanas  
**Dependencias:** Fases 1-2 completadas  
**Objetivo:** Implementar la UI de gobernanza DAO y operaciones.

#### 5.6.1 Gobernanza

**Vista de propuestas:**

```
┌─────────────────────────────────────────────────────────────┐
│  Governance Proposals                                       │
│  [All] [Active] [Passed] [Rejected] [Executed]              │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────────────────────────────────────────────┐   │
│  │ #42 Update KYC Parameters                           │   │
│  │ Status: 🟢 Voting (5 days left)                     │   │
│  │ Proposer: cosmos1abc...                             │   │
│  │ For: 65% ████████████████░░░░░░░░░░░░░░░░░░░░░░░░  │   │
│  │ Against: 20% ██████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  │   │
│  │ Abstain: 15% ████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  │   │
│  │ Quorum: 45% / 40% required ✅                       │   │
│  │ [View Details] [Vote]                               │   │
│  └─────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

**Detalle de propuesta:**

```
┌─────────────────────────────────────────────────────────────┐
│  Proposal #42: Update KYC Parameters                        │
├─────────────────────────────────────────────────────────────┤
│  Status: 🟢 Voting Period                                   │
│  Ends in: 5 days, 3 hours                                   │
│  Proposer: cosmos1abc...                                    │
├─────────────────────────────────────────────────────────────┤
│  Description:                                               │
│  This proposal aims to update the KYC parameters to...      │
│  [Rich text with markdown support]                          │
├─────────────────────────────────────────────────────────────┤
│  Changes:                                                   │
│  ┌─────────────────────────────────────────────────────┐   │
│  │ kyc_ttl_seconds: 31536000 → 63072000                │   │
│  │ aml_ttl_seconds: 31536000 → 63072000                │   │
│  └─────────────────────────────────────────────────────┘   │
├─────────────────────────────────────────────────────────────┤
│  Voting:                                                    │
│  [👍 Vote For] [👎 Vote Against] [⚪ Abstain]               │
│  Your voting power: 1,234 AEGIS                             │
├─────────────────────────────────────────────────────────────┤
│  Discussion (12 comments)                                   │
│  [Comment input...]                                         │
└─────────────────────────────────────────────────────────────┘
```

**Criterios de Aceptación:**
- [ ] Lista de propuestas con filtros y búsqueda
- [ ] Detalle con descripción rica (markdown)
- [ ] Visualización de cambios propuestos (diff)
- [ ] Voting con confirmación
- [ ] Progress bars de votación
- [ ] Contador de tiempo restante
- [ ] Sistema de comentarios
- [ ] Notificaciones de nuevas propuestas
- [ ] Timeline de ejecución (timelock)

#### 5.6.2 Audit Logs

**Interfaz de logs:**

```
┌─────────────────────────────────────────────────────────────┐
│  Audit Logs                                                 │
│  🔍 Search... [Date Range ▼] [Action Type ▼] [User ▼]       │
├─────────────────────────────────────────────────────────────┤
│  Timestamp          │ Action              │ User     │ Tx    │
├─────────────────────┼─────────────────────┼──────────┼───────┤
│  2026-12-27 14:32   │ Credential Issued   │ admin... │ 0x... │
│  2026-12-27 14:30   │ Identity Registered │ ops...   │ 0x... │
│  2026-12-27 14:15   │ Proposal Voted      │ user...  │ 0x... │
│  2026-12-27 13:45   │ Merkle Root Updated │ system   │ 0x... │
└─────────────────────────────────────────────────────────────┘
```

**Criterios de Aceptación:**
- [ ] Logs inmutables (solo lectura)
- [ ] Filtros avanzados (fecha, acción, usuario)
- [ ] Búsqueda full-text
- [ ] Export a CSV/JSON
- [ ] Detalle expandible por entrada
- [ ] Link al explorador de bloques
- [ ] Retención configurable (90 días por defecto)

---

### ♿ FASE 7: Accesibilidad y Performance

**Duración:** 1 semana  
**Dependencias:** Fases 3-6 completadas  
**Objetivo:** Garantizar accesibilidad WCAG 2.1 AA y performance óptima.

#### 5.7.1 Accesibilidad (WCAG 2.1 AA)

**Checklist por componente:**

- [ ] **Keyboard Navigation**: Todos los elementos interactivos accesibles con Tab
- [ ] **Focus Indicators**: Focus visible en todos los elementos
- [ ] **ARIA Labels**: Todos los iconos y elementos no-textuales con labels
- [ ] **Color Contrast**: Ratio mínimo 4.5:1 para texto normal
- [ ] **Screen Reader**: Probado con NVDA/VoiceOver
- [ ] **Motion Preferences**: Respeta `prefers-reduced-motion`
- [ ] **Form Labels**: Todos los inputs con labels asociados
- [ ] **Error Messages**: Mensajes de error claros y específicos
- [ ] **Skip Links**: Skip to content link en todas las páginas
- [ ] **Language**: Atributo `lang` en HTML

**Herramientas de testing:**
- `axe-core` para testing automatizado
- `Lighthouse` para auditoría general
- Testing manual con screen readers
- Testing con keyboard-only navigation

**Criterios de Aceptación:**
- [ ] 0 violaciones críticas en axe-core
- [ ] Lighthouse accessibility score > 95
- [ ] Testing manual completado con screen readers
- [ ] Todos los flujos principales navegables con teclado
- [ ] Documentación de accesibilidad en `docs/accessibility.md`

#### 5.7.2 Performance

**Métricas objetivo (Core Web Vitals):**

| Métrica | Objetivo | Medición |
|---------|----------|----------|
| **LCP** (Largest Contentful Paint) | < 2.5s | Lighthouse |
| **FID** (First Input Delay) | < 100ms | Lighthouse |
| **CLS** (Cumulative Layout Shift) | < 0.1 | Lighthouse |
| **FCP** (First Contentful Paint) | < 1.8s | Lighthouse |
| **TTI** (Time to Interactive) | < 3.8s | Lighthouse |

**Optimizaciones a implementar:**

1. **Code Splitting**
   - Lazy loading de rutas
   - Dynamic imports para componentes pesados
   - Prefetching de rutas probables

2. **Image Optimization**
   - Next.js Image component
   - WebP/AVIF formats
   - Lazy loading
   - Responsive sizes

3. **Data Fetching**
   - React Query / SWR para caching
   - Optimistic updates
   - Prefetching crítico
   - Pagination con cursor

4. **Bundle Size**
   - Tree shaking
   - Eliminar dependencias no usadas
   - Bundle analyzer en CI

5. **Rendering**
   - Server Components donde sea posible
   - Streaming SSR
   - Static generation para páginas públicas

**Criterios de Aceptación:**
- [ ] Lighthouse performance score > 90
- [ ] Todas las Core Web Vitals en verde
- [ ] Bundle size < 500KB (gzipped)
- [ ] Time to Interactive < 3s en 4G
- [ ] Bundle analyzer integrado en CI
- [ ] Performance budgets en CI (falla si se excede)

---

### 📚 FASE 8: Documentación y Handoff

**Duración:** 1 semana  
**Dependencias:** Todas las fases anteriores  
**Objetivo:** Documentar el design system y preparar handoff.

#### 5.8.1 Documentación del Design System

**Storybook completo con:**
- Todos los componentes documentados
- Ejemplos de uso (stories)
- Props documentadas con descriptions
- Do's and Don'ts
- Accessibility notes
- Design decisions

**Guías de uso:**
- `docs/design-system/getting-started.md`
- `docs/design-system/components.md`
- `docs/design-system/patterns.md`
- `docs/design-system/accessibility.md`

**Criterios de Aceptación:**
- [ ] Storybook publicado en URL accesible
- [ ] Todos los componentes tienen stories
- [ ] Ejemplos de código copiables
- [ ] Guías de uso completas

#### 5.8.2 Documentación de Flujos de Usuario

**Flujos documentados:**
- Onboarding de nuevo usuario
- Registro de identidad
- Emisión de credencial
- Generación de prueba ZK
- Creación de propuesta de gobernanza
- Integración vía API

**Formato:**
- Diagramas de flujo (Mermaid)
- Screenshots anotados
- Videos cortos (Loom)
- FAQ por flujo

**Criterios de Aceptación:**
- [ ] Todos los flujos principales documentados
- [ ] Diagramas de flujo en Mermaid
- [ ] Screenshots actualizados
- [ ] Videos para flujos complejos

#### 5.8.3 Handoff a Equipo

**Material de handoff:**
- Presentación del nuevo diseño
- Sesiones de training (2-3 sesiones)
- Q&A documentado
- Canal de soporte dedicado (Slack)

**Criterios de Aceptación:**
- [ ] Presentación completada
- [ ] Al menos 2 sesiones de training
- [ ] Q&A documentado
- [ ] Canal de soporte activo
- [ ] Feedback recogido y procesado

---

## 6. Secciones del Sistema - Detalle Funcional

### 6.1 Overview (Dashboard)

**Propósito:** Vista de alto nivel del estado de la red de identidad.

**Funcionalidades:**
- Métricas clave en tiempo real
- Activity feed de eventos recientes
- System health indicators
- Quick actions (emitir credencial, registrar identidad)
- Alerts y notificaciones

**Usuarios principales:** Administradores, Compliance Officers

**KPIs de la sección:**
- Tiempo en página < 2 min (vista rápida)
- Click en quick actions > 30%

### 6.2 Identity

**Propósito:** Gestión del ciclo de vida de identidades DID.

**Funcionalidades:**
- Directory con búsqueda y filtros
- Registro de nuevas identidades (wizard)
- Perfiles detallados con tabs
- Gestión de niveles de verificación
- Suspensión y revocación

**Usuarios principales:** Compliance Officers, Administradores

**KPIs de la sección:**
- Task success rate > 95%
- Time to register identity < 5 min

### 6.3 Credentials

**Propósito:** Emisión y gestión de Credenciales Verificables.

**Funcionalidades:**
- Lista de credenciales emitidas
- Wizard de emisión con templates
- Detalle de credencial con proof
- Revocation registry
- Templates personalizables

**Usuarios principales:** Compliance Officers, Issuers

**KPIs de la sección:**
- Credenciales emitidas por día
- Error rate en emisión < 1%

### 6.4 Privacy & ZK

**Propósito:** Generación y verificación de pruebas Zero-Knowledge.

**Funcionalidades:**
- Generador de pruebas con circuitos predefinidos
- Verificador de pruebas
- Nullifier registry
- PII Vault con gestión de acceso

**Usuarios principales:** Usuarios finales, Developers

**KPIs de la sección:**
- Pruebas generadas exitosamente > 98%
- Tiempo de generación < 30s

### 6.5 Merkle Anchors

**Propósito:** Visualización y gestión de Merkle Roots.

**Funcionalidades:**
- Current root con detalles
- History de roots anteriores
- Explorer de pruebas de inclusión
- Sync status con cadenas externas

**Usuarios principales:** Developers, Auditores

**KPIs de la sección:**
- Roots actualizados cada X bloques
- Sync status 100% healthy

### 6.6 Governance

**Propósito:** Gobernanza descentralizada de parámetros de red.

**Funcionalidades:**
- Lista de propuestas con filtros
- Detalle con voting
- Creación de propuestas
- Parámetros de red
- Timeline de ejecución

**Usuarios principales:** Token holders, Validadores

**KPIs de la sección:**
- Participación en votaciones > 40%
- Propuestas ejecutadas a tiempo

### 6.7 Integrations

**Propósito:** Conexión con sistemas externos y APIs.

**Funcionalidades:**
- API keys management
- Webhooks configuration
- Connected chains (IBC)
- Developer documentation

**Usuarios principales:** Developers, Integradores

**KPIs de la sección:**
- API keys activas
- Webhooks funcionando > 99%

### 6.8 Settings

**Propósito:** Configuración del sistema y preferencias.

**Funcionalidades:**
- Network configuration
- Security (roles, 2FA)
- Audit logs
- Preferencias de usuario (theme, idioma)

**Usuarios principales:** Administradores

**KPIs de la sección:**
- Configuraciones completadas
- Security score > 90%

---

## 7. Stack Tecnológico Recomendado

### 7.1 Core Stack

| Categoría | Tecnología | Justificación |
|-----------|-----------|---------------|
| **Framework** | Next.js 14+ (App Router) | SSR, RSC, performance |
| **Lenguaje** | TypeScript (strict) | Type safety |
| **Estilos** | Tailwind CSS + CSS Modules | Utility-first + scoped |
| **Componentes** | shadcn/ui + Radix UI | Accesibilidad, customización |
| **Estado** | Zustand + React Query | Simple + server state |
| **Forms** | React Hook Form + Zod | Performance + validación |
| **Animaciones** | Framer Motion | Fluid, performant |
| **Iconos** | Lucide React | Consistente, tree-shakeable |
| **Gráficos** | Recharts | Flexible, React-native |
| **Blockchain** | @cosmjs/cosmwasm-stargate | Oficial CosmWasm |

### 7.2 Herramientas de Desarrollo

| Categoría | Tecnología | Propósito |
|-----------|-----------|-----------|
| **Documentación** | Storybook | Design system docs |
| **Testing** | Vitest + React Testing Library | Unit + component |
| **E2E Testing** | Playwright | Flujos completos |
| **Linting** | ESLint + Prettier | Code quality |
| **Bundle Analysis** | @next/bundle-analyzer | Performance |
| **A11y Testing** | axe-core + pa11y | Accesibilidad |
| **Monitoring** | Sentry | Error tracking |
| **Analytics** | PostHog (self-hosted) | Product analytics |

### 7.3 Infraestructura

| Categoría | Tecnología | Propósito |
|-----------|-----------|-----------|
| **Hosting** | Vercel / Cloudflare Pages | Edge deployment |
| **CDN** | Cloudflare | Static assets |
| **Monitoring** | Grafana Cloud | Metrics |
| **Logging** | Loki + Grafana | Logs centralizados |
| **Secrets** | Doppler / Vault | Secret management |

---

## 8. Criterios de Aceptación Globales

### 8.1 Criterios Transversales (aplican a todas las fases)

**Calidad de Código:**
- [ ] TypeScript strict mode activado
- [ ] 0 errores de `tsc --noEmit`
- [ ] ESLint sin warnings
- [ ] Prettier formateando consistentemente
- [ ] Cobertura de tests > 80%

**Accesibilidad:**
- [ ] WCAG 2.1 AA en todos los componentes
- [ ] Navegación completa por teclado
- [ ] Screen reader compatible
- [ ] Color contrast ratio > 4.5:1

**Performance:**
- [ ] Lighthouse score > 90 en todas las categorías
- [ ] Core Web Vitals en verde
- [ ] Bundle size optimizado
- [ ] Time to Interactive < 3s

**Responsive:**
- [ ] Mobile (320px+)
- [ ] Tablet (768px+)
- [ ] Desktop (1024px+)
- [ ] Large desktop (1440px+)

**Browser Support:**
- [ ] Chrome (últimas 2 versiones)
- [ ] Firefox (últimas 2 versiones)
- [ ] Safari (últimas 2 versiones)
- [ ] Edge (últimas 2 versiones)

**Seguridad:**
- [ ] Sin vulnerabilidades en dependencias (`npm audit`)
- [ ] CSP headers configurados
- [ ] XSS protection
- [ ] CSRF protection
- [ ] Input sanitization

**Internacionalización:**
- [ ] Soporte para inglés y español
- [ ] RTL support (preparado para futuro)
- [ ] Formato de fechas, números localizado
- [ ] Strings externalizados (no hardcodeados)

### 8.2 Definition of Done por Feature

Cada feature debe cumplir:
- [ ] Código implementado y revisado (PR aprobado)
- [ ] Tests unitarios escritos y pasando
- [ ] Tests de integración si aplica
- [ ] Storybook stories creadas
- [ ] Documentación actualizada
- [ ] Accesibilidad verificada
- [ ] Performance verificada
- [ ] Responsive verificado
- [ ] Cross-browser verificado
- [ ] QA aprobado
- [ ] Product Owner aprobado
- [ ] Desplegado en staging
- [ ] Feedback de usuarios recogido

---

## 9. Métricas de Éxito UX

### 9.1 Métricas Cuantitativas

| Métrica | Baseline Actual | Objetivo 3 meses | Objetivo 6 meses |
|---------|-----------------|------------------|------------------|
| Task Success Rate | ~60% | > 85% | > 95% |
| Time on Task (registro) | ~15 min | < 8 min | < 5 min |
| Error Rate | ~10% | < 5% | < 2% |
| SUS Score | ~50 | > 70 | > 80 |
| NPS | ~20 | > 40 | > 50 |
| Support Tickets/mes | ~50 | < 30 | < 20 |
| Feature Adoption (30d) | ~40% | > 60% | > 75% |

### 9.2 Métricas Cualitativas

**Feedback de usuarios (recogido trimestralmente):**
- "La interfaz es clara y profesional"
- "Encuentro lo que necesito rápidamente"
- "Los flujos son intuitivos"
- "Me siento seguro usando el sistema"
- "Recomendaría el producto"

### 9.3 Herramientas de Medición

| Herramienta | Métricas | Frecuencia |
|-------------|----------|------------|
| **PostHog** | Product analytics, funnels | Continuo |
| **Sentry** | Errores, performance | Continuo |
| **Lighthouse CI** | Performance, a11y | Cada deploy |
| **Hotjar** | Heatmaps, recordings | Mensual |
| **User Interviews** | Feedback cualitativo | Trimestral |
| **SUS Survey** | Usabilidad percibida | Trimestral |

---

## 10. Gestión de Riesgos

### 10.1 Matriz de Riesgos

| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| **Scope creep** | Alta | Alto | Fases bien definidas, criterios de aceptación claros |
| **Retrasos en design system** | Media | Alto | Empezar con shadcn/ui como base, no construir todo desde cero |
| **Baja adopción por usuarios** | Media | Alto | Involucrar usuarios desde Fase 0, testing continuo |
| **Problemas de performance** | Media | Medio | Performance budgets en CI, monitoring desde día 1 |
| **Deuda técnica en accesibilidad** | Alta | Alto | A11y como requisito en DoD, no como afterthought |
| **Inconsistencias en el diseño** | Media | Medio | Design system estricto, reviews de diseño |
| **Cambios de requisitos** | Media | Alto | Arquitectura flexible, componentes composables |
| **Dependencies vulnerabilities** | Baja | Alto | `npm audit` en CI, actualizaciones regulares |

### 10.2 Plan de Contingencia

**Si una fase se retrasa:**
1. Revaluar scope de la fase (¿qué es MVP?)
2. Mover features no-críticos a fase siguiente
3. Asignar recursos adicionales si es posible
4. Comunicar delay a stakeholders

**Si hay feedback negativo de usuarios:**
1. Recoger feedback específico (qué, dónde, por qué)
2. Priorizar fixes en siguiente sprint
3. Comunicar cambios a usuarios
4. Medir impacto de los cambios

**Si hay problemas técnicos graves:**
1. Rollback a versión estable si es necesario
2. Post-mortem documentado
3. Fix priorizado en siguiente sprint
4. Lecciones aprendidas compartidas

---

## 📊 Resumen de Entregables por Fase

| Fase | Duración | Entregable Principal | Dependencias |
|------|----------|---------------------|--------------|
| **Fase 0** | 1 sem | Auditoría UX + Research | Ninguna |
| **Fase 1** | 2 sem | Design System completo | Fase 0 |
| **Fase 2** | 1 sem | Layout + Navegación | Fase 1 |
| **Fase 3** | 2 sem | Dashboard + Data Viz | Fase 2 |
| **Fase 4** | 2 sem | Flujos de Identidad | Fase 2 |
| **Fase 5** | 2 sem | Compliance + Privacy | Fase 2 |
| **Fase 6** | 1.5 sem | Gobernanza + Ops | Fase 2 |
| **Fase 7** | 1 sem | A11y + Performance | Fases 3-6 |
| **Fase 8** | 1 sem | Documentación + Handoff | Todas |
| **Total** | **~14.5 semanas** | **UI/UX institucional completa** | |
---

## 💡 Consideraciones Finales

### Lo que este roadmap NO hace

- ❌ No redefine la arquitectura de información del backend
- ❌ No cambia los contratos CosmWasm
- ❌ No implementa features nuevas (solo refactoriza las existentes)
- ❌ No migra a otro framework (se mantiene en Next.js)

### Lo que este roadmap SÍ hace

- ✅ Transforma la UI en una experiencia institucional de clase mundial
- ✅ Establece un design system reutilizable y escalable
- ✅ Mejora drásticamente la UX de todos los flujos
- ✅ Garantiza accesibilidad y performance
- ✅ Documenta exhaustivamente el sistema
- ✅ Prepara el frontend para el crecimiento futuro

### Éxito del proyecto depende de:

- **Disciplina** en seguir el design system
- **Testing continuo** con usuarios reales
- **Comunicación transparente** con stakeholders
- **Flexibilidad** para ajustar según feedback
- **Compromiso** con la calidad y accesibilidad

---

**Fin del Documento**
