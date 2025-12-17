using System.Text.RegularExpressions;

namespace ConsoleApp1advent_of_code_2025_day3;

class Program
{
    static void Main(string[] args)
    {
        try
        {
            string fileContent = File.ReadAllText("../../../input.txt");
            Console.WriteLine(fileContent);
            Console.WriteLine(RunPart1(fileContent));
            Console.WriteLine(RunPart2(fileContent));
        }
        catch (IOException e)
        {
            Console.WriteLine($"Error reading file: {e.Message}");
        }
        
    }
    public static int RunPart1(string input)
    {
        string[] batteries = input.Split("\n");

        int total = 0;   
        foreach (string batterie in batteries)       
            total += Enumerable.Range(0, batterie.Length - 1)
                .SelectMany(i => Enumerable.Range(i + 1, batterie.Length - i - 1),
                    (i, j) => (batterie[i] - '0') * 10 + (batterie[j] - '0'))
                .Max();
        
        return total;
    }
       
    public static long RunPart2(string input)
    {
        long total = 0;

        foreach (string batterie in input.Split('\n'))
        {
            if (string.IsNullOrWhiteSpace(batterie))
                continue;

            string best = PickBest12(batterie.Trim());
            total += long.Parse(best);
        }

        return total;
    }

    static string PickBest12(string s)
    {
        const int K = 12;
        int n = s.Length;

        List<char> stack = new(K);

        for (int i = 0; i < n; i++)
        {
            char c = s[i];

            while (stack.Count > 0 &&
                   stack[^1] < c &&
                   stack.Count - 1 + (n - i) >= K)
            {
                stack.RemoveAt(stack.Count - 1);
            }

            if (stack.Count < K)
                stack.Add(c);
        }

        return new string(stack.ToArray());
    }

}
