<p align="center">
  <h1 align="center">🚀 Full-Stack Portfolio</h1>
  <p align="center">
    A modern, high-performance portfolio website built with Rust and Svelte
    <br />
    <a href="#features"><strong>Explore Features »</strong></a>
    <br />
    <br />
    <a href="#getting-started">Quick Start</a>
    ·
    <a href="https://github.com/mdjobayerarafat/fullstackprotfolio-rust/issues">Report Bug</a>
    ·
    <a href="https://github.com/mdjobayerarafat/fullstackprotfolio-rust/issues">Request Feature</a>
  </p>
</p>

<p align="center">
  <a href="https://github.com/mdjobayerarafat/fullstackprotfolio-rust/blob/main/LICENSE">
    <img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License" />
  </a>
  <a href="https://www.rust-lang.org/">
    <img src="https://img.shields.io/badge/rust-1.70+-orange.svg" alt="Rust" />
  </a>
  <a href="https://svelte.dev/">
    <img src="https://img.shields.io/badge/svelte-5.0-ff3e00.svg" alt="Svelte" />
  </a>
  <a href="https://tailwindcss.com/">
    <img src="https://img.shields.io/badge/tailwindcss-4.0-38bdf8.svg" alt="TailwindCSS" />
  </a>
</p>

---

## 📖 Table of Contents

- [About](#about)
- [Features](#features)
- [Tech Stack](#tech-stack)
- [Architecture](#architecture)
- [Getting Started](#getting-started)
  - [Prerequisites](#prerequisites)
  - [Backend Setup](#backend-setup)
  - [Frontend Setup](#frontend-setup)
- [API Documentation](#api-documentation)
- [Project Structure](#project-structure)
- [Configuration](#configuration)
- [Deployment](#deployment)
- [Contributing](#contributing)
- [License](#license)

---

## 🎯 About

This is a **full-stack portfolio application** designed to showcase your projects, skills, experience, and education in a beautiful, responsive interface. It features a **blazingly fast Rust backend** powered by Actix-web and a **modern Svelte 5 frontend** with TailwindCSS.

The project includes a complete **admin dashboard** for managing all portfolio content without touching code, JWT-based authentication, and a contact form system.

---

## ✨ Features

### 🌐 Public Portfolio
- **Profile Section** - Display your bio, social links, and contact information
- **Projects Showcase** - Feature your best work with images, descriptions, and live/GitHub links
- **Skills Display** - Categorized skills with proficiency levels
- **Experience Timeline** - Professional experience with company details
- **Education History** - Academic background and achievements
- **Contact Form** - Allow visitors to send messages directly

### 🔐 Admin Dashboard
- **Secure Authentication** - JWT-based login with bcrypt password hashing
- **Full CRUD Operations** - Manage all portfolio content
- **Dashboard Analytics** - Overview of projects, skills, messages, and more
- **Multi-user Support** - Create and manage admin users
- **Message Management** - View and manage contact form submissions

### 🛡️ Security
- **JWT Authentication** - Secure token-based API access
- **Password Hashing** - bcrypt encryption for all passwords
- **CORS Configuration** - Configurable cross-origin resource sharing
- **Input Validation** - Server-side validation for all inputs

---

## 🛠️ Tech Stack

### Backend
| Technology | Purpose |
|------------|---------|
| [Rust](https://www.rust-lang.org/) | Systems programming language |
| [Actix-web](https://actix.rs/) | High-performance web framework |
| [SQLite](https://www.sqlite.org/) | Lightweight, embedded database |
| [r2d2](https://github.com/sfackler/r2d2) | Database connection pooling |
| [jsonwebtoken](https://github.com/Keats/jsonwebtoken) | JWT authentication |
| [bcrypt](https://github.com/Keats/rust-bcrypt) | Password hashing |
| [Serde](https://serde.rs/) | Serialization/Deserialization |

### Frontend
| Technology | Purpose |
|------------|---------|
| [Svelte 5](https://svelte.dev/) | Reactive UI framework |
| [SvelteKit](https://kit.svelte.dev/) | Full-stack framework |
| [TypeScript](https://www.typescriptlang.org/) | Type-safe JavaScript |
| [TailwindCSS 4](https://tailwindcss.com/) | Utility-first CSS |
| [Vite](https://vitejs.dev/) | Fast build tool |

---

## 🏗️ Architecture

```
┌─────────────────┐     HTTP/REST      ┌─────────────────┐
│                 │◄──────────────────►│                 │
│  Svelte 5       │                    │  Actix-web      │
│  Frontend       │                    │  Backend        │
│                 │     JSON API       │                 │
│  - SvelteKit    │◄──────────────────►│  - REST API     │
│  - TailwindCSS  │                    │  - JWT Auth     │
│  - TypeScript   │                    │  - SQLite DB    │
│                 │                    │                 │
└─────────────────┘                    └─────────────────┘
     Port 5173                              Port 8080
```

---

## 🚀 Getting Started

### Prerequisites

- **Rust** (1.70 or later) - [Install Rust](https://rustup.rs/)
- **Node.js** (18 or later) - [Install Node.js](https://nodejs.org/)
- **pnpm** (recommended) - [Install pnpm](https://pnpm.io/installation)

### Backend Setup

1. **Navigate to the backend directory:**
   ```bash
   cd backend_test
   ```

2. **Create environment file (optional):**
   ```bash
   cp .env.example .env
   ```

3. **Configure environment variables:**
   ```env
   DATABASE_URL=portfolio.db
   JWT_SECRET=your-super-secret-key-change-in-production
   RUST_LOG=info
   ```

4. **Build and run the server:**
   ```bash
   cargo run
   ```

   The API server will start at `http://127.0.0.1:8080`

5. **Create your first admin user:**
   ```bash
   # The first time you run the server, use the API to create an admin:
   curl -X POST http://localhost:8080/api/auth/register \
     -H "Content-Type: application/json" \
     -d '{"username": "admin", "email": "admin@example.com", "password": "your-secure-password"}'
   ```

### Frontend Setup

1. **Navigate to the frontend directory:**
   ```bash
   cd frontend
   ```

2. **Install dependencies:**
   ```bash
   pnpm install
   ```

3. **Start the development server:**
   ```bash
   pnpm dev
   ```

   The frontend will be available at `http://localhost:5173`

---

## 📚 API Documentation

### Public Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/api/health` | Health check |
| `GET` | `/api/portfolio` | Get complete portfolio data |
| `GET` | `/api/profile` | Get profile information |
| `GET` | `/api/projects` | List all projects |
| `GET` | `/api/projects/featured` | List featured projects |
| `GET` | `/api/projects/:id` | Get single project |
| `GET` | `/api/skills` | List all skills |
| `GET` | `/api/experiences` | List all experiences |
| `GET` | `/api/education` | List all education |
| `POST` | `/api/contact` | Submit contact form |

### Authentication Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| `POST` | `/api/auth/login` | Login and receive JWT |
| `POST` | `/api/auth/logout` | Logout (invalidate token) |

### Protected Admin Endpoints

> 🔒 Requires `Authorization: Bearer <token>` header

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/api/admin/dashboard` | Dashboard statistics |
| `GET` | `/api/admin/me` | Current user info |
| `GET/POST` | `/api/admin/users` | List/Create admin users |
| `PUT/DELETE` | `/api/admin/users/:id` | Update/Delete admin user |
| `POST` | `/api/admin/profile` | Create profile |
| `PUT` | `/api/admin/profile/:id` | Update profile |
| `POST` | `/api/admin/projects` | Create project |
| `PUT/DELETE` | `/api/admin/projects/:id` | Update/Delete project |
| `POST` | `/api/admin/skills` | Create skill |
| `PUT/DELETE` | `/api/admin/skills/:id` | Update/Delete skill |
| `POST` | `/api/admin/experiences` | Create experience |
| `PUT/DELETE` | `/api/admin/experiences/:id` | Update/Delete experience |
| `POST` | `/api/admin/education` | Create education |
| `PUT/DELETE` | `/api/admin/education/:id` | Update/Delete education |
| `GET` | `/api/admin/messages` | List contact messages |
| `DELETE` | `/api/admin/messages/:id` | Delete message |

---

## 📁 Project Structure

```
.
├── backend_test/           # Rust backend
│   ├── Cargo.toml          # Rust dependencies
│   └── src/
│       ├── main.rs         # Application entry point & routes
│       ├── auth.rs         # JWT authentication logic
│       ├── db.rs           # Database initialization & queries
│       ├── error.rs        # Custom error types
│       ├── handlers.rs     # Request handlers
│       └── models.rs       # Data models & DTOs
│
├── frontend/               # Svelte frontend
│   ├── package.json        # Node dependencies
│   ├── svelte.config.js    # SvelteKit configuration
│   ├── vite.config.ts      # Vite configuration
│   ├── tailwind.config.js  # TailwindCSS configuration
│   └── src/
│       ├── app.html        # HTML template
│       ├── lib/
│       │   ├── api.ts      # API client
│       │   ├── types.ts    # TypeScript types
│       │   ├── stores/     # Svelte stores
│       │   └── components/ # Reusable components
│       └── routes/
│           ├── +page.svelte       # Home page
│           ├── +layout.svelte     # Root layout
│           ├── login/             # Login page
│           └── admin/             # Admin dashboard
│
└── README.md               # This file
```

---

## ⚙️ Configuration

### Backend Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `DATABASE_URL` | SQLite database file path | `portfolio.db` |
| `JWT_SECRET` | Secret key for JWT signing | (required) |
| `RUST_LOG` | Logging level | `info` |

### Frontend Environment Variables

Create a `.env` file in the `frontend/` directory:

```env
VITE_API_URL=http://localhost:8080/api
```

---

## 🌐 Deployment

### Backend (Docker)

```dockerfile
FROM rust:1.75-alpine AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM alpine:latest
RUN apk add --no-cache sqlite-libs
COPY --from=builder /app/target/release/backend_test /usr/local/bin/
EXPOSE 8080
CMD ["backend_test"]
```

### Frontend (Vercel/Netlify)

1. Connect your repository to Vercel or Netlify
2. Set the build command: `pnpm build`
3. Set the output directory: `build`
4. Configure environment variables

### Using Docker Compose

```yaml
version: '3.8'
services:
  backend:
    build: ./backend_test
    ports:
      - "8080:8080"
    environment:
      - DATABASE_URL=/data/portfolio.db
      - JWT_SECRET=${JWT_SECRET}
    volumes:
      - portfolio-data:/data

  frontend:
    build: ./frontend
    ports:
      - "3000:3000"
    environment:
      - VITE_API_URL=http://backend:8080/api
    depends_on:
      - backend

volumes:
  portfolio-data:
```

---

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. **Fork the repository**
2. **Create your feature branch:**
   ```bash
   git checkout -b feature/amazing-feature
   ```
3. **Commit your changes:**
   ```bash
   git commit -m 'Add some amazing feature'
   ```
4. **Push to the branch:**
   ```bash
   git push origin feature/amazing-feature
   ```
5. **Open a Pull Request**

### Development Guidelines

- Follow Rust best practices and idioms
- Use TypeScript strictly (no `any` types)
- Write meaningful commit messages
- Add tests for new features
- Update documentation as needed

---

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

## 🙏 Acknowledgments

- [Actix-web](https://actix.rs/) - Powerful Rust web framework
- [Svelte](https://svelte.dev/) - Cybernetically enhanced web apps
- [TailwindCSS](https://tailwindcss.com/) - Utility-first CSS framework
- [SQLite](https://www.sqlite.org/) - Self-contained database engine

---

<p align="center">
  Made with ❤️ by <a href="https://github.com/mdjobayerarafat">Md Jobayer Arafat</a>
</p>

<p align="center">
  <a href="#-full-stack-portfolio">Back to top ⬆️</a>
</p>
