FROM ghcr.io/foundry-rs/foundry:stable AS build
USER root
WORKDIR /src
COPY contracts/ src/
RUN forge build --root /src --contracts src --use 0.6.12 -o /out

FROM python:3.12-slim
WORKDIR /app
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt
COPY app.py .
COPY --from=build /out/Challenge.sol/Challenge.json /app/Challenge.json
USER 1000
EXPOSE 8000
CMD ["uvicorn", "app:app", "--host", "0.0.0.0", "--port", "8000"]