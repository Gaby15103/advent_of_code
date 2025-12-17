FROM mcr.microsoft.com/dotnet/runtime:9.0 AS base
USER $APP_UID
WORKDIR /app

FROM mcr.microsoft.com/dotnet/sdk:9.0 AS build
ARG BUILD_CONFIGURATION=Release
WORKDIR /src
COPY ["ConsoleApp1advent_of_code_2025_day3/ConsoleApp1advent_of_code_2025_day3.csproj", "ConsoleApp1advent_of_code_2025_day3/"]
RUN dotnet restore "ConsoleApp1advent_of_code_2025_day3/ConsoleApp1advent_of_code_2025_day3.csproj"
COPY . .
WORKDIR "/src/ConsoleApp1advent_of_code_2025_day3"
RUN dotnet build "./ConsoleApp1advent_of_code_2025_day3.csproj" -c $BUILD_CONFIGURATION -o /app/build

FROM build AS publish
ARG BUILD_CONFIGURATION=Release
RUN dotnet publish "./ConsoleApp1advent_of_code_2025_day3.csproj" -c $BUILD_CONFIGURATION -o /app/publish /p:UseAppHost=false

FROM base AS final
WORKDIR /app
COPY --from=publish /app/publish .
ENTRYPOINT ["dotnet", "ConsoleApp1advent_of_code_2025_day3.dll"]
