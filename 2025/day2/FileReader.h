#pragma once
#include <string>
#include <utility>

std::string trim(const std::string &s);
std::pair<long long, long long> splitRange(const std::string &s);
bool isInvalidIDPart1(const std::string &id);
bool isInvalidIDPart2(const std::string &id);
