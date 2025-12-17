#include <iostream>
#include <fstream>
#include <sstream>
#include "FileReader.h"

long long sumInvalidIDs(const std::string &filename, bool part2=false) {
    std::ifstream file(filename);
    if (!file.is_open()) {
        std::cerr << "Failed to open file!" << std::endl;
        return 0;
    }

    std::string line;
    long long sum = 0;

    while (std::getline(file, line)) {
        std::stringstream ss(line);
        std::string range;
        while (std::getline(ss, range, ',')) {
            if (range.empty()) continue;
            auto [start, end] = splitRange(range);
            for (long long id = start; id <= end; ++id) {
                std::string idStr = std::to_string(id);
                if ((part2 ? isInvalidIDPart2(idStr) : isInvalidIDPart1(idStr))) {
                    sum += id;
                }
            }
        }
    }

    return sum;
}

int main() {
    std::string filename = "../input.txt";

    long long part1 = sumInvalidIDs(filename, false);
    std::cout << "Part 1 sum of invalid IDs: " << part1 << std::endl;

    long long part2 = sumInvalidIDs(filename, true);
    std::cout << "Part 2 sum of invalid IDs: " << part2 << std::endl;

    return 0;
}
