.PHONY: demo-up demo-down demo-logs demo-restart demo-rebuild

demo-up:
	@echo "Starting JupyterLab + Dagger demo container..."
	docker compose -f docker-compose.demo.yml up -d

demo-rebuild:
	@echo "Rebuilding container (incremental)..."
	docker compose -f docker-compose.demo.yml build
	docker compose -f docker-compose.demo.yml up -d

demo-rebuild-full:
	@echo "Rebuilding container (full, no cache)..."
	docker compose -f docker-compose.demo.yml build --no-cache
	docker compose -f docker-compose.demo.yml up -d

demo-down:
	@echo "Stopping demo container..."
	docker compose -f docker-compose.demo.yml down

demo-logs:
	docker compose -f docker-compose.demo.yml logs -f

demo-restart:
	@echo "Restarting demo container..."
	docker compose -f docker-compose.demo.yml restart

.PHONY: help

help:
	@echo "Available commands:"
	@echo "  make demo-up        - Start JupyterLab + Dagger container"
	@echo "  make demo-down      - Stop container"
	@echo "  make demo-logs      - Show container logs"
	@echo "  make demo-restart   - Restart container"
	@echo "  make demo-rebuild   - Rebuild (incremental) and start"
	@echo "  make demo-rebuild-full - Rebuild (full, no cache) and start"
