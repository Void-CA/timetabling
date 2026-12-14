SHELL := /usr/bin/env bash

.DEFAULT_GOAL := help

.PHONY: help install dev backend frontend build serve test fmt clean distclean

help: ## Muestra los comandos disponibles
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "%-12s %s\n", $$1, $$2}'

install: ## Instala dependencias del frontend
	pnpm --dir web install

dev: install ## Levanta backend y frontend en desarrollo
	@echo "Backend:  http://127.0.0.1:3000"
	@echo "Frontend: http://127.0.0.1:5173"
	@trap 'kill $$BACKEND $$FRONTEND 2>/dev/null || true' EXIT INT TERM; \
	cargo run & BACKEND=$$!; \
	pnpm --dir web dev & FRONTEND=$$!; \
	wait

backend: ## Levanta solo el backend Axum
	cargo run

frontend: install ## Levanta solo el frontend Vite
	pnpm --dir web dev

build: ## Compila frontend y backend en modo release
	pnpm --dir web build
	cargo build --release
