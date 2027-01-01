# 🌾 PANGANUSA

<p align="center">
  <strong>Transparent Food Price Monitoring & Intelligence Platform</strong>
  <br />
  Making food prices more transparent, accessible, and accountable.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Status-Active%20Development-2E8B57?style=for-the-badge" alt="Project Status" />
  <img src="https://img.shields.io/badge/Frontend-Next.js-black?style=for-the-badge&logo=next.js" alt="Next.js" />
  <img src="https://img.shields.io/badge/Backend-Rust-orange?style=for-the-badge&logo=rust" alt="Rust" />
  <img src="https://img.shields.io/badge/API-Axum-8B4513?style=for-the-badge" alt="Axum" />
  <img src="https://img.shields.io/badge/Database-MariaDB-blue?style=for-the-badge&logo=mariadb" alt="MariaDB" />
</p>

---

## 🌱 About PANGANUSA

**PANGANUSA** is an independent technology initiative focused on building a transparent, accessible, and data-driven food price monitoring platform for Indonesia.

The platform aims to help consumers, producers, farmers, and other stakeholders better understand food price movements across regions and market levels.

By bringing together publicly available reference data and community-contributed observations, PANGANUSA seeks to make food price information easier to access, compare, and understand.

### 🎯 Our Mission

- **Price Transparency** — Improve public access to food price information.
- **Market Intelligence** — Provide insights into regional price differences and market movements.
- **Producer Empowerment** — Help producers gain better visibility into market conditions and selling prices.
- **Public Participation** — Enable communities to contribute verified price observations.
- **Data Accountability** — Encourage reliable, traceable, and contextualized food price information.

> **Harga Terbuka, Produsen Berdaya.**

---

## ✨ Core Features

| Feature                     | Description                                                     | Status            |
| --------------------------- | --------------------------------------------------------------- | ----------------- |
| 📊 Food Price Monitoring    | Monitor food commodity prices across different regions.         | 🟡 In Development |
| 📈 Price History            | Explore historical price movements and trends.                  | 🟡 In Development |
| 🌍 Regional Comparison      | Compare commodity prices between markets and regions.           | 🟡 In Development |
| 🔗 Price Chain Transparency | Understand price differences across market distribution levels. | 🟡 In Development |
| 👨‍🌾 Producer Dashboard       | Provide producers with access to relevant market information.   | 🟡 In Development |
| 📝 Community Reporting      | Allow users to submit food price observations.                  | 🟡 In Development |
| 🔐 Authentication           | User registration and login through the backend API.            | 🟢 Implemented    |
| 🛡️ Data Verification        | Support validation and moderation of submitted observations.    | 🟡 Planned        |

**Legend:** 🟢 Implemented · 🟡 In Development · ⚪ Planned

---

## 🏗️ Technology Stack

PANGANUSA uses a modern full-stack architecture designed for maintainability, performance, and scalability.

### Frontend

- **Next.js** — React-based web application framework.
- **TypeScript** — Type-safe application development.
- **Tailwind CSS** — Utility-first styling.

### Backend

- **Rust** — High-performance systems programming language.
- **Axum** — Asynchronous web framework for building REST APIs.
- **SQLx** — Async SQL toolkit with compile-time query checking.

### Database

- **MariaDB** — Relational database management system.
- **MySQL-compatible schema** — Structured storage for application data.

### Development Environment

- **XAMPP** — Local MariaDB development environment.
- **Cargo** — Rust package manager and build system.
- **npm** — Frontend package management.

---

## 🧩 System Architecture

```text
                    PANGANUSA PLATFORM
                            │
                            ▼
                 ┌────────────────────┐
                 │   Next.js Frontend │
                 │   TypeScript       │
                 └─────────┬──────────┘
                           │
                     HTTP / REST API
                           │
                           ▼
                 ┌────────────────────┐
                 │    Rust Backend   │
                 │       Axum         │
                 └─────────┬──────────┘
                           │
                           ▼
                 ┌────────────────────┐
                 │       SQLx         │
                 │  Database Layer    │
                 └─────────┬──────────┘
                           │
                           ▼
                 ┌────────────────────┐
                 │      MariaDB       │
                 │   XAMPP Database   │
                 └────────────────────┘
```

---

## 📁 Project Structure

```text
PANGANUSA/
│
├── backend/
│   ├── docs/
│   │   ├── database-integration.md
│   │   └── api-standards.md
│   ├── src/
│   ├── migrations/
│   ├── .env.example
│   ├── Cargo.toml
│   └── README.md
│
├── public/
├── src/
│   ├── app/
│   ├── components/
│   ├── lib/
│   ├── types/
│   └── mocks/
│
├── .env.example
├── package.json
└── README.md
```

---

## 🚀 Getting Started

Follow these instructions to run PANGANUSA locally.

### Prerequisites

Make sure you have installed:

- [Node.js](https://nodejs.org/)
- [npm](https://www.npmjs.com/)
- [Rust](https://www.rust-lang.org/tools/install)
- [Cargo](https://doc.rust-lang.org/cargo/)
- [XAMPP](https://www.apachefriends.org/)

You should also have an existing XAMPP MariaDB service running.

### 1. Clone the Repository

```bash
git clone <repository-url>
cd PANGANUSA
```

### 2. Configure the Database

Start the existing MariaDB service through XAMPP.

Review the database integration guide:

```text
backend/docs/database-integration.md
```

**Important:** Before running any migration, review the target database and its existing schema. Never run migrations against an unreviewed database.

The migration tool intentionally refuses to migrate a manually created non-empty schema without SQLx migration history.

### 3. Configure the Backend

Navigate to the backend directory:

```bash
cd backend
```

Create your environment configuration:

```bash
cp .env.example .env
```

Update `backend/.env` with your actual XAMPP database name, username, password, and connection settings.

### 4. Start the Backend API

From the `backend/` directory:

```bash
cargo run
```

The API should be available at:

```text
http://127.0.0.1:8080
```

Check the health endpoints:

| Endpoint               | Purpose                                           |
| ---------------------- | ------------------------------------------------- |
| `/api/v1/health/live`  | Check whether the API process is alive.           |
| `/api/v1/health/ready` | Check whether the API is ready to serve requests. |

### 5. Configure the Frontend

Open a separate terminal and return to the project root.

Create the frontend environment file:

```bash
cp .env.example .env.local
```

Configure the API base URL:

```env
NEXT_PUBLIC_API_BASE_URL=http://127.0.0.1:8080
```

**Important:** Use the same hostname consistently (`localhost` or `127.0.0.1`) in your browser and API URLs to ensure session cookies work correctly.

### 6. Run the Frontend

Install dependencies:

```bash
npm install
```

Start the development server:

```bash
npm run dev
```

Open PANGANUSA in your browser:

```text
http://localhost:3000
```

---

## 🔌 API Integration Status

PANGANUSA is currently transitioning from frontend prototypes to a fully integrated backend architecture.

| Module                                  | Integration Status    |
| --------------------------------------- | --------------------- |
| Authentication (`/login`)               | 🟢 Backend Integrated |
| Registration (`/register`)              | 🟢 Backend Integrated |
| Food Price Monitoring (`/harga-pangan`) | 🟢 Backend Integrated |
| Price History                           | 🟡 Frontend Demo      |
| Regional Comparison                     | 🟡 Frontend Demo      |
| Price Chain Transparency                | 🟡 Frontend Demo      |
| Producer Dashboard                      | 🟡 Frontend Demo      |
| Community Reporting                     | 🟡 Frontend Demo      |
| Admin Dashboard                         | 🟡 Frontend Demo      |

**Development Note:** Features marked as Frontend Demo still use illustrative data. They are not yet connected to fully implemented backend business workflows.

---

## 🧪 Validation & Quality Checks

Before submitting changes, run the following validation commands.

### Frontend Validation

```bash
npm run lint
npx tsc --noEmit
npm run build
```

### Backend Validation

Run these commands from the `backend/` directory:

```bash
cargo fmt --all -- --check
cargo check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

These checks help maintain code consistency, catch potential issues, and verify application behavior.

---

## 📚 Documentation

For more technical information, refer to the following documentation:

| Document                                                     | Description                                             |
| ------------------------------------------------------------ | ------------------------------------------------------- |
| [Backend Documentation](backend/README.md)                   | Backend setup, architecture, and development.           |
| [Database Integration](backend/docs/database-integration.md) | Database configuration and migration safety.            |
| [API Standards](backend/docs/api-standards.md)               | API conventions, standards, and implementation details. |

---

## 📊 Data Transparency & Integrity

Food prices are not always directly comparable.

A commodity's observed price may vary depending on:

- **Commodity Grade** — Quality, classification, and product specifications.
- **Measurement Unit** — Kilograms, liters, bunches, packages, and other units.
- **Geographical Region** — Province, city, district, and local market conditions.
- **Market Level** — Producer, distributor, wholesaler, or retailer.
- **Observation Time** — Date and time when the price was recorded.
- **Data Source** — Government references, producers, market participants, and community submissions.

PANGANUSA treats publicly displayed prices as **observations, not absolute or universally applicable market values**.

The platform aims to preserve context so users can make meaningful comparisons without misleading conclusions.

Community-submitted observations are intended to undergo validation and verification before being treated as reliable information.

---

## 🛣️ Roadmap

- [x] Initial Next.js frontend development.
- [x] Food price monitoring interface.
- [x] Rust and Axum backend foundation.
- [x] Authentication API integration.
- [x] Initial food price API integration.
- [ ] Complete backend business workflows.
- [ ] Historical price tracking and visualization.
- [ ] Regional food price comparison.
- [ ] Price distribution chain analysis.
- [ ] Producer dashboard.
- [ ] Community reporting and verification system.
- [ ] Administrative moderation dashboard.
- [ ] Public deployment.

---

## 🤝 Contributing

PANGANUSA is an independent project, and discussions, technical feedback, and collaboration are welcome.

If you are interested in contributing ideas, improving the platform, or discussing food price transparency, feel free to open an issue or submit a pull request.

Every contribution can help make food price information more accessible and meaningful.

---

## 📄 License

License information will be added once the project's licensing terms have been established.

---

<p align="center">
  <strong>PANGANUSA</strong>
  <br />
  Harga Terbuka, Produsen Berdaya.
  <br /><br />
  <sub>Built with purpose for a more transparent Indonesian food ecosystem. 🇮🇩</sub>
</p>
