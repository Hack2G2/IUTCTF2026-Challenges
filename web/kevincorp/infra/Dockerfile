FROM docker.io/library/maven:3.9-eclipse-temurin-21 AS build
WORKDIR /src
COPY pom.xml ./
RUN mvn -q dependency:go-offline
COPY src ./src
RUN mvn -q package

FROM docker.io/library/eclipse-temurin:21-jre
RUN useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin kevincorp
COPY --from=build /src/target/kevincorp.jar /app/kevincorp.jar
COPY entrypoint.sh /entrypoint.sh
USER kevincorp
EXPOSE 8080
ENTRYPOINT ["/bin/bash", "/entrypoint.sh"]
