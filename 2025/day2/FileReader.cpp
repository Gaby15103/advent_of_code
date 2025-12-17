#include "FileReader.h"
#include <algorithm>
#include <cctype>
#include <stdexcept>

std::string trim(const std::string &s) {
    size_t start = 0;
    while (start < s.size() && std::isspace(s[start])) start++;

    if (!s.empty() && (unsigned char)s[start] == 0xEF && s.size() >= 3 &&
        (unsigned char)s[start+1] == 0xBB && (unsigned char)s[start+2] == 0xBF) {
        start += 3;
        }

    size_t end = s.size();
    while (end > start && std::isspace(s[end-1])) end--;
    return s.substr(start, end-start);
}

std::pair<long long, long long> splitRange(const std::string &s) {
    std::string trimmed = trim(s);
    if (trimmed.empty()) return {0, 0};

    size_t dash = trimmed.find('-');
    if (dash == std::string::npos) throw std::invalid_argument("No dash in range");

    std::string first = trimmed.substr(0, dash);
    std::string second = trimmed.substr(dash + 1);

    if (first.empty() || second.empty())
        throw std::invalid_argument("Invalid range: " + trimmed);

    long long start = std::stoll(first);
    long long end   = std::stoll(second);

    return {start, end};
}


bool isInvalidIDPart1(const std::string &id) {
    if (id.size() % 2 != 0 || id[0] == '0') return false;
    size_t half = id.size() / 2;
    return id.substr(0, half) == id.substr(half);
}

bool isInvalidIDPart2(const std::string &id) {
    if (id.size() < 2 || id[0] == '0') return false;
    for (size_t len = 1; len <= id.size()/2; ++len) {
        if (id.size() % len != 0) continue;
        std::string pattern = id.substr(0, len);
        std::string repeated;
        for (size_t i = 0; i < id.size()/len; ++i) repeated += pattern;
        if (repeated == id) return true;
    }
    return false;
}
