import Data.List (nub, tails)

connected :: String -> String -> Bool
connected xs ys = length xs == length ys
    && unique (map fst ps)
    && unique (map snd ps)
  where
    ps = nub (zip xs ys)
    unique l = length l == length (nub l)

pairs :: [String] -> [(String, String)]
pairs xs =
  [(x,y) | (x:rest) <- tails xs, y <- rest]

findGroup :: [String] -> String -> [String]
findGroup allWords start = explore [start] []
  where
    explore [] visited = visited

    explore (current:queue) visited
      | current `elem` visited = explore queue visited
      | otherwise =
        let neighbors = filter (connected current) allWords
        in explore (queue ++ neighbors) (current : visited)

countGroups :: [String] -> Int
countGroups [] = 0
countGroups (x:xs) = 1 + countGroups remaining
  where
    group = findGroup (x:xs) x
    remaining = filter (`notElem` group) xs

main :: IO ()
main = do
  text <- readFile "../inputs/inputstring.txt"
  let ws = lines text
  print (countGroups ws)
