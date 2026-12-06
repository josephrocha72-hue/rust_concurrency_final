Final::Cycles

Step 0) Perplexity. It’s a feeling that something is a bit off or odd. It is still familiar. Grabs your attention. It motivates you to look closer.

“Find a problem”

The feeling of perplexity comes from the word jobs. The definition of a job is a task or duty that needs to be done. The feeling of perplexity is not from the word or definition itself but how it relates to the problem. What is a job or jobs in regard to the problem? 

Step 1) Read and understand the problem. Outlining the problem statement, you can ask ‘clarifying questions.’ We are on the same page and we know what we are working with

The problem is to fix and improve on time it takes to complete the jobs. We are given the GitHub repository for the project and are only to make changes to the solution.rs and tests.rs files. For the tests.rs file, the condition is to add any tests and leave Baseline and the client’s tests as they are. There are 1,000 jobs, 70% of the jobs are “Io” jobs which basically wait on Input/Output. The remaining amount of jobs are “Cpu” jobs which cost from the 100 budget. 

Step 2) Give it a shot as far as you can humanly reach and then ask AI for hints and then try again human approach.

Attempt: I am getting stuck on where and how to start the problem. I know that I am only to make changes in solution.rs and tests.rs but I’m still a bit unfamiliar with the topics of concurrency and scheduling.
Consultation: I asked AI to help me start solving a problem like this, and the problem was broken up into different steps.  
Implementation: First, we would make sure that “Counters” and “Capacity” never exceed “8” worker threads or “100” budget by reserving the CPU budget in the “on_dispatch” function instead of the “on_start” function. 


Step 3) Share your thoughts with your friends and write them here.

Joel Luna: 

Thomas Rendon: Cycle 2: Fixing Budget Reservation

Attempt: I worked on figuring out why the program was going over the budget limit of 100.

Consultation: I learned that the budget was being reserved when a job started instead of when it was dispatched.

Implementation: I changed the budget reservation so the budget is counted as soon as a job is dispatched. This helped prevent the program from exceeding the budget limit.



Step 4) Reflections. Connecting what you knew only before engaging with this problem to what you read about and understood, to what you tried on your own, to what you have found out talking to your friends.

I knew about the topics that are found in this problem, specifically concurrency and scheduling. I am only unfamiliar with the implementation. With the help of AI and friends I was able to better understand the problem and how to find the solution.
